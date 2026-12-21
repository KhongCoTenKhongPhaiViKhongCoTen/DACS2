use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row};

use crate::{
    services::{auth::AuthUser, problem_files, runner},
    state::AppState,
};

const MAX_CODE_BYTES: usize = 65_536;
const MAX_INPUT_BYTES: usize = 1_048_576;

#[derive(Serialize)]
pub struct CodeResponse {
    language: &'static str,
    judge_mode: String,
    code: String,
}

#[derive(Deserialize)]
pub struct SaveCodeInput {
    code: String,
}

#[derive(Deserialize)]
pub struct RunCodeInput {
    #[serde(default)]
    code: Option<String>,
    input: String,
}

#[derive(Deserialize)]
pub struct SubmitCodeInput {
    #[serde(default)]
    code: Option<String>,
}

#[derive(Serialize)]
pub struct SubmitTestResult {
    ordinal: u16,
    is_hidden: bool,
    verdict: String,
    runtime_ms: u32,
    score: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    input: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    actual_output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stderr: Option<String>,
}

#[derive(Serialize)]
pub struct SubmitResponse {
    submission_id: u64,
    status: String,
    verdict: Option<String>,
    passed_count: usize,
    total_count: usize,
    earned_score: u32,
    total_score: u32,
    runtime_ms: u32,
    compile_message: Option<String>,
    results: Vec<SubmitTestResult>,
}

#[derive(FromRow, Serialize)]
pub struct SubmissionSummary {
    id: u64,
    status: String,
    verdict: Option<String>,
    runtime_ms: Option<u32>,
    created_at: String,
}

struct PublishedProblemMeta {
    id: u64,
    slug: String,
    version: u32,
    judge_mode: String,
    time_limit_ms: u32,
    memory_limit_mb: u16,
}

fn database_status(error: sqlx::Error) -> StatusCode {
    tracing::error!("Problem code database error: {error}");
    StatusCode::INTERNAL_SERVER_ERROR
}

fn validate_code(code: &str) -> Result<(), StatusCode> {
    if code.trim().is_empty() || code.len() > MAX_CODE_BYTES {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn published_problem_meta(
    state: &AppState,
    slug: &str,
) -> Result<Option<PublishedProblemMeta>, StatusCode> {
    let row = sqlx::query(
        "SELECT id, slug, version, judge_mode, time_limit_ms, memory_limit_mb FROM problems \
         WHERE slug = ? AND status = 'published' LIMIT 1",
    )
    .bind(slug)
    .fetch_optional(&state.db)
    .await
    .map_err(database_status)?;

    Ok(row.map(|row| PublishedProblemMeta {
        id: row.try_get::<u64, _>("id").unwrap_or_default(),
        slug: row.try_get::<String, _>("slug").unwrap_or_default(),
        version: row.try_get::<u32, _>("version").unwrap_or(1),
        judge_mode: row
            .try_get::<String, _>("judge_mode")
            .unwrap_or_else(|_| "leetcode".to_owned()),
        time_limit_ms: row.try_get::<u32, _>("time_limit_ms").unwrap_or(1_000),
        memory_limit_mb: row.try_get::<u16, _>("memory_limit_mb").unwrap_or(128),
    }))
}

async fn saved_code(
    state: &AppState,
    user: &AuthUser,
    problem: &PublishedProblemMeta,
) -> Result<String, StatusCode> {
    let row = sqlx::query(
        "SELECT source_code FROM problem_code_drafts \
         WHERE user_id = ? AND problem_id = ? LIMIT 1",
    )
    .bind(user.user_id as i64)
    .bind(problem.id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(database_status)?;

    Ok(row
        .map(|row| row.try_get::<String, _>("source_code"))
        .transpose()
        .map_err(database_status)?
        .unwrap_or_else(|| {
            problem_files::starter_code_for_problem(problem.id, &problem.slug, &problem.judge_mode)
        }))
}

async fn upsert_draft(
    state: &AppState,
    user: &AuthUser,
    problem_id: u64,
    code: &str,
) -> Result<(), StatusCode> {
    sqlx::query(
        "INSERT INTO problem_code_drafts (user_id, problem_id, source_code) \
         VALUES (?, ?, ?) \
         ON DUPLICATE KEY UPDATE source_code = VALUES(source_code)",
    )
    .bind(user.user_id as i64)
    .bind(problem_id as i64)
    .bind(code)
    .execute(&state.db)
    .await
    .map_err(database_status)?;
    Ok(())
}

fn load_driver_code(problem: &PublishedProblemMeta) -> Result<Option<String>, StatusCode> {
    if problem.judge_mode != "leetcode" {
        return Ok(None);
    }
    let (driver_code, _) = problem_files::read_workspace_files(problem.id, Some(&problem.slug))
        .map_err(|error| {
            tracing::error!(problem_id = problem.id, %error, "Could not read driver main.cpp");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Some(driver_code))
}

fn map_runner_error<T>(
    err: runner::RunnerError,
    make_err: impl Fn(StatusCode, &'static str, &'static str) -> T,
) -> T {
    match err {
        runner::RunnerError::Unavailable => make_err(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "Docker không khả dụng. Hãy khởi động Docker và kiểm tra image C++.",
        ),
        runner::RunnerError::Timeout => make_err(
            StatusCode::GATEWAY_TIMEOUT,
            "time_limit",
            "Quá thời gian chờ thực thi sandbox.",
        ),
        runner::RunnerError::InvalidInput => make_err(
            StatusCode::BAD_REQUEST,
            "error",
            "Mã nguồn hoặc input chưa hợp lệ.",
        ),
        runner::RunnerError::Configuration => make_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Cấu hình sandbox chưa hợp lệ.",
        ),
        runner::RunnerError::System => make_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Không đọc được kết quả từ sandbox.",
        ),
    }
}

pub async fn get(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(slug): Path<String>,
) -> Result<Json<CodeResponse>, StatusCode> {
    let Some(problem) = published_problem_meta(&state, &slug).await? else {
        return Err(StatusCode::NOT_FOUND);
    };
    let code = saved_code(&state, &user, &problem).await?;

    Ok(Json(CodeResponse {
        language: "cpp17",
        judge_mode: problem.judge_mode,
        code,
    }))
}

pub async fn save(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(slug): Path<String>,
    Json(input): Json<SaveCodeInput>,
) -> Result<StatusCode, StatusCode> {
    validate_code(&input.code)?;
    let Some(problem) = published_problem_meta(&state, &slug).await? else {
        return Err(StatusCode::NOT_FOUND);
    };

    upsert_draft(&state, &user, problem.id, &input.code).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn run(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(slug): Path<String>,
    Json(input): Json<RunCodeInput>,
) -> Result<Json<runner::RunOutput>, (StatusCode, Json<runner::RunOutput>)> {
    let error = |status, kind: &str, message: &str| {
        (
            status,
            Json(runner::RunOutput {
                kind: kind.to_owned(),
                stdout: String::new(),
                stderr: message.to_owned(),
                exit_code: None,
            }),
        )
    };

    if input.input.len() > MAX_INPUT_BYTES {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "error",
            "Input vượt quá 1 MiB.",
        ));
    }

    let Some(problem) = published_problem_meta(&state, &slug)
        .await
        .map_err(|status| {
            error(
                status,
                "error",
                "Không đọc được bài tập hoặc dữ liệu đã gửi.",
            )
        })?
    else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "error",
            "Không tìm thấy bài tập đã xuất bản.",
        ));
    };

    let code = match input.code {
        Some(code) => code,
        None => saved_code(&state, &user, &problem)
            .await
            .map_err(|status| error(status, "error", "Không đọc được mã đã lưu."))?,
    };
    if validate_code(&code).is_err() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "error",
            "Mã nguồn phải không rỗng và tối đa 64 KiB.",
        ));
    }

    let driver_code = load_driver_code(&problem).map_err(|status| {
        error(
            status,
            "error",
            "Không đọc được file driver main.cpp của bài.",
        )
    })?;
    let limits = runner::RunLimits {
        time_limit_ms: problem.time_limit_ms,
        memory_limit_mb: problem.memory_limit_mb,
    };

    match runner::run_cpp17_with_mode(&code, driver_code.as_deref(), &input.input, &limits).await {
        Ok(output) => Ok(Json(output)),
        Err(err) => Err(map_runner_error(err, error)),
    }
}

pub async fn submit(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(slug): Path<String>,
    Json(input): Json<SubmitCodeInput>,
) -> Result<(StatusCode, Json<SubmitResponse>), (StatusCode, Json<runner::RunOutput>)> {
    let error = |status, kind: &str, message: &str| {
        (
            status,
            Json(runner::RunOutput {
                kind: kind.to_owned(),
                stdout: String::new(),
                stderr: message.to_owned(),
                exit_code: None,
            }),
        )
    };

    let Some(problem) = published_problem_meta(&state, &slug)
        .await
        .map_err(|status| error(status, "error", "Không đọc được thông tin bài tập."))?
    else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "error",
            "Không tìm thấy bài tập đã xuất bản.",
        ));
    };

    let code = match input.code {
        Some(code) => code,
        None => saved_code(&state, &user, &problem)
            .await
            .map_err(|status| error(status, "error", "Không đọc được mã đã lưu."))?,
    };
    if validate_code(&code).is_err() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "error",
            "Mã nguồn phải không rỗng và tối đa 64 KiB.",
        ));
    }
    let _ = upsert_draft(&state, &user, problem.id, &code).await;

    let mut tx = state.db.begin().await.map_err(|err| {
        tracing::error!("Could not start submission transaction: {err}");
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Không tạo được bản ghi bài nộp.",
        )
    })?;

    let insert = sqlx::query(
        "INSERT INTO submissions (user_id, problem_id, problem_version, language, source_code, status, started_at) \
         VALUES (?, ?, ?, 'cpp17', ?, 'queued', NULL)",
    )
    .bind(user.user_id as i64)
    .bind(problem.id as i64)
    .bind(problem.version as i64)
    .bind(&code)
    .execute(&mut *tx)
    .await
    .map_err(|err| {
        tracing::error!("Could not insert submission: {err}");
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Không tạo được bản ghi bài nộp.",
        )
    })?;
    let submission_id = insert.last_insert_id();

    sqlx::query(
        "INSERT INTO judge_jobs (submission_id, state, attempts, available_at) \
         VALUES (?, 'queued', 0, CURRENT_TIMESTAMP(3))",
    )
    .bind(submission_id as i64)
    .execute(&mut *tx)
    .await
    .map_err(|err| {
        tracing::error!("Could not insert judge job: {err}");
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Không tạo được hàng đợi chấm bài.",
        )
    })?;

    tx.commit().await.map_err(|err| {
        tracing::error!("Could not commit submission: {err}");
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Không tạo được bài nộp.",
        )
    })?;

    Ok((
        StatusCode::ACCEPTED,
        Json(SubmitResponse {
            submission_id,
            status: "queued".to_owned(),
            verdict: None,
            passed_count: 0,
            total_count: 0,
            earned_score: 0,
            total_score: 0,
            runtime_ms: 0,
            compile_message: None,
            results: Vec::new(),
        }),
    ))
}

pub async fn list_submissions(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(slug): Path<String>,
) -> Result<Json<Vec<SubmissionSummary>>, StatusCode> {
    let Some(problem) = published_problem_meta(&state, &slug).await? else {
        return Err(StatusCode::NOT_FOUND);
    };

    let rows = sqlx::query_as::<_, SubmissionSummary>(
        "SELECT id, status, verdict, runtime_ms, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at \
         FROM submissions WHERE user_id = ? AND problem_id = ? \
         ORDER BY created_at DESC, id DESC LIMIT 20",
    )
    .bind(user.user_id as i64)
    .bind(problem.id as i64)
    .fetch_all(&state.db)
    .await
    .map_err(database_status)?;

    Ok(Json(rows))
}

#[derive(Serialize)]
pub struct SubmissionDetail {
    submission_id: u64,
    status: String,
    verdict: Option<String>,
    source_code: String,
    passed_count: usize,
    total_count: usize,
    earned_score: u32,
    total_score: u32,
    runtime_ms: u32,
    compile_message: Option<String>,
    results: Vec<SubmitTestResult>,
}

pub async fn get_submission(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(submission_id): Path<u64>,
) -> Result<Json<SubmissionDetail>, StatusCode> {
    let row = sqlx::query(
        "SELECT id, user_id, problem_id, problem_version, status, verdict, source_code, runtime_ms, compile_message \
         FROM submissions WHERE id = ? LIMIT 1",
    )
    .bind(submission_id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(database_status)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let owner_id: u64 = row.try_get("user_id").map_err(database_status)?;
    if owner_id != user.user_id {
        return Err(StatusCode::NOT_FOUND);
    }

    let status: String = row.try_get("status").map_err(database_status)?;
    let verdict: Option<String> = row.try_get("verdict").map_err(database_status)?;
    let source_code: String = row.try_get("source_code").map_err(database_status)?;
    let runtime_ms: Option<u32> = row.try_get("runtime_ms").map_err(database_status)?;
    let compile_message: Option<String> =
        row.try_get("compile_message").map_err(database_status)?;
    let problem_id: u64 = row.try_get("problem_id").map_err(database_status)?;
    let problem_version: u32 = row.try_get("problem_version").map_err(database_status)?;

    let problem_row = sqlx::query("SELECT slug FROM problems WHERE id = ? LIMIT 1")
        .bind(problem_id as i64)
        .fetch_optional(&state.db)
        .await
        .map_err(database_status)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let slug: String = problem_row.try_get("slug").map_err(database_status)?;

    let stored_tests =
        problem_files::load_test_cases(&state.db, problem_id, Some(&slug), problem_version)
            .await
            .map_err(database_status)?;
    let total_count = stored_tests.len();
    let total_score = stored_tests.iter().map(|test| test.score).sum();

    let result_rows = sqlx::query(
        "SELECT ordinal, verdict, runtime_ms FROM submission_test_results \
         WHERE submission_id = ? ORDER BY ordinal",
    )
    .bind(submission_id as i64)
    .fetch_all(&state.db)
    .await
    .map_err(database_status)?;

    let mut passed_count = 0usize;
    let mut earned_score = 0u32;
    let mut results = Vec::with_capacity(result_rows.len());
    for result_row in result_rows {
        let ordinal: u16 = result_row.try_get("ordinal").map_err(database_status)?;
        let test_verdict: String = result_row.try_get("verdict").map_err(database_status)?;
        let test_runtime: u32 = result_row.try_get("runtime_ms").unwrap_or(0);
        let test = stored_tests.iter().find(|item| item.ordinal == ordinal);
        let is_hidden = test.map(|item| item.is_hidden).unwrap_or(true);
        let score = test.map(|item| item.score).unwrap_or(0);

        if test_verdict == "accepted" {
            passed_count += 1;
            earned_score = earned_score.saturating_add(score);
        }

        let (input, expected_output) = if is_hidden {
            (None, None)
        } else {
            (
                test.map(|item| item.input.clone()),
                test.map(|item| item.expected_output.clone()),
            )
        };

        results.push(SubmitTestResult {
            ordinal,
            is_hidden,
            verdict: test_verdict.clone(),
            runtime_ms: test_runtime,
            score: if test_verdict == "accepted" { score } else { 0 },
            input,
            expected_output,
            actual_output: None,
            stderr: None,
        });
    }

    Ok(Json(SubmissionDetail {
        submission_id,
        status,
        verdict,
        source_code,
        passed_count,
        total_count,
        earned_score,
        total_score,
        runtime_ms: runtime_ms.unwrap_or(0),
        compile_message,
        results,
    }))
}
