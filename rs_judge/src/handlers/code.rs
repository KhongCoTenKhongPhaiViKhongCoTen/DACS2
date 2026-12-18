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
    verdict: String,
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

    let driver_code = load_driver_code(&problem)
        .map_err(|status| error(status, "error", "Không đọc được file driver main.cpp của bài."))?;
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
) -> Result<Json<SubmitResponse>, (StatusCode, Json<runner::RunOutput>)> {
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

    let stored_tests = problem_files::load_test_cases(
        &state.db,
        problem.id,
        Some(&problem.slug),
        problem.version,
    )
    .await
    .map_err(|err| {
        tracing::error!(problem_id = problem.id, %err, "Could not load test case files");
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Không đọc được tệp test case của bài tập.",
        )
    })?;

    if stored_tests.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "error",
            "Bài tập chưa có bộ test để chấm.",
        ));
    }

    let driver_code = load_driver_code(&problem)
        .map_err(|status| error(status, "error", "Không đọc được file driver main.cpp của bài."))?;

    let insert = sqlx::query(
        "INSERT INTO submissions (user_id, problem_id, problem_version, language, source_code, status, started_at) \
         VALUES (?, ?, ?, 'cpp17', ?, 'running', CURRENT_TIMESTAMP(3))",
    )
    .bind(user.user_id as i64)
    .bind(problem.id as i64)
    .bind(problem.version as i64)
    .bind(&code)
    .execute(&state.db)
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

    let inputs: Vec<String> = stored_tests.iter().map(|t| t.input.clone()).collect();
    let limits = runner::RunLimits {
        time_limit_ms: problem.time_limit_ms,
        memory_limit_mb: problem.memory_limit_mb,
    };

    let outcome = match runner::judge_cpp17(&code, driver_code.as_deref(), &inputs, &limits).await
    {
        Ok(outcome) => outcome,
        Err(err) => {
            let _ = sqlx::query(
                "UPDATE submissions SET status = 'finished', verdict = 'system_error', finished_at = CURRENT_TIMESTAMP(3) WHERE id = ?",
            )
            .bind(submission_id as i64)
            .execute(&state.db)
            .await;
            return Err(map_runner_error(err, error));
        }
    };

    let total_count = stored_tests.len();
    let total_score: u32 = stored_tests.iter().map(|t| t.score).sum();

    match outcome {
        runner::JudgeOutcome::CompileError { message } => {
            let _ = sqlx::query(
                "UPDATE submissions SET status = 'finished', verdict = 'compilation_error', compile_message = ?, finished_at = CURRENT_TIMESTAMP(3) \
                 WHERE id = ?",
            )
            .bind(&message)
            .bind(submission_id as i64)
            .execute(&state.db)
            .await;

            Ok(Json(SubmitResponse {
                submission_id,
                verdict: "compilation_error".to_owned(),
                passed_count: 0,
                total_count,
                earned_score: 0,
                total_score,
                runtime_ms: 0,
                compile_message: Some(message),
                results: Vec::new(),
            }))
        }
        runner::JudgeOutcome::Executed { tests } => {
            let mut overall_verdict = "accepted".to_owned();
            let mut passed_count = 0usize;
            let mut earned_score = 0u32;
            let mut total_runtime_ms = 0u32;
            let mut results = Vec::with_capacity(total_count);

            for (test, exec) in stored_tests.iter().zip(tests.iter()) {
                let test_verdict = if exec.exit_code == Some(124) {
                    "time_limit_exceeded"
                } else if exec.exit_code != Some(0) {
                    "runtime_error"
                } else if runner::normalize_judge_output(&exec.stdout)
                    == runner::normalize_judge_output(&test.expected_output)
                {
                    "accepted"
                } else {
                    "wrong_answer"
                };

                if test_verdict == "accepted" {
                    passed_count += 1;
                    earned_score = earned_score.saturating_add(test.score);
                } else if overall_verdict == "accepted" {
                    overall_verdict = test_verdict.to_owned();
                }

                total_runtime_ms = total_runtime_ms.saturating_add(exec.runtime_ms);

                let _ = sqlx::query(
                    "INSERT INTO submission_test_results (submission_id, ordinal, verdict, runtime_ms) \
                     VALUES (?, ?, ?, ?)",
                )
                .bind(submission_id as i64)
                .bind(test.ordinal as i64)
                .bind(test_verdict)
                .bind(exec.runtime_ms as i64)
                .execute(&state.db)
                .await;

                results.push(SubmitTestResult {
                    ordinal: test.ordinal,
                    is_hidden: test.is_hidden,
                    verdict: test_verdict.to_owned(),
                    runtime_ms: exec.runtime_ms,
                    score: if test_verdict == "accepted" {
                        test.score
                    } else {
                        0
                    },
                    input: (!test.is_hidden).then(|| test.input.clone()),
                    expected_output: (!test.is_hidden).then(|| test.expected_output.clone()),
                    actual_output: (!test.is_hidden).then(|| exec.stdout.clone()),
                    stderr: (!test.is_hidden && !exec.stderr.is_empty())
                        .then(|| exec.stderr.clone()),
                });
            }

            let _ = sqlx::query(
                "UPDATE submissions SET status = 'finished', verdict = ?, runtime_ms = ?, finished_at = CURRENT_TIMESTAMP(3) \
                 WHERE id = ?",
            )
            .bind(&overall_verdict)
            .bind(total_runtime_ms as i64)
            .bind(submission_id as i64)
            .execute(&state.db)
            .await;

            Ok(Json(SubmitResponse {
                submission_id,
                verdict: overall_verdict,
                passed_count,
                total_count,
                earned_score,
                total_score,
                runtime_ms: total_runtime_ms,
                compile_message: None,
                results,
            }))
        }
    }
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
        "SELECT id, verdict, runtime_ms, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at \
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
