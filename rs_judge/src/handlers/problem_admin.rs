use axum::{
    Extension, Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySql, Row, Transaction};
use std::{collections::HashSet, process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

use crate::{
    services::{auth::AuthUser, problem_files},
    state::AppState,
};

#[derive(Deserialize)]
pub struct ProblemInput {
    slug: String,
    title: String,
    statement_md: String,
    input_description: String,
    output_description: String,
    constraints_md: String,
    difficulty: String,
    time_limit_ms: u32,
    memory_limit_mb: u16,
    #[serde(default)]
    judge_mode: Option<String>,
    #[serde(default)]
    driver_code: Option<String>,
    #[serde(default)]
    starter_code: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    examples: Vec<ExampleInput>,
    #[serde(default)]
    test_cases: Vec<TestCaseInput>,
}

#[derive(Deserialize, Serialize, FromRow)]
pub struct ExampleInput {
    input: String,
    output: String,
    explanation: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct TestCaseInput {
    input: String,
    expected_output: String,
    is_hidden: bool,
    score: u32,
    #[serde(default)]
    input_file: Option<String>,
    #[serde(default)]
    output_file: Option<String>,
}

#[derive(FromRow, Serialize)]
pub(crate) struct DraftSummary {
    id: u64,
    slug: String,
    title: String,
    status: String,
    difficulty: String,
    version: u32,
}

#[derive(FromRow)]
struct DraftRow {
    id: u64,
    owner_id: u64,
    slug: String,
    title: String,
    statement_md: String,
    input_description: String,
    output_description: String,
    constraints_md: String,
    difficulty: String,
    time_limit_ms: u32,
    memory_limit_mb: u16,
    judge_mode: String,
    status: String,
    version: u32,
}

#[derive(Serialize)]
pub(crate) struct DraftDetail {
    id: u64,
    slug: String,
    title: String,
    statement_md: String,
    input_description: String,
    output_description: String,
    constraints_md: String,
    difficulty: String,
    time_limit_ms: u32,
    memory_limit_mb: u16,
    judge_mode: String,
    driver_code: String,
    starter_code: String,
    status: String,
    version: u32,
    tags: Vec<String>,
    examples: Vec<ExampleInput>,
    test_cases: Vec<TestCaseInput>,
}

fn ensure_editor(user: &AuthUser) -> Result<(), StatusCode> {
    if matches!(user.role.as_str(), "editor" | "admin") {
        Ok(())
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

fn can_manage(user: &AuthUser, owner_id: u64) -> bool {
    user.role == "admin" || (user.role == "editor" && user.user_id == owner_id)
}

fn effective_judge_mode(input: &ProblemInput) -> &str {
    input.judge_mode.as_deref().unwrap_or("leetcode")
}

async fn check_workspace_access(
    state: &AppState,
    user: &AuthUser,
    id: u64,
) -> Result<(), StatusCode> {
    ensure_editor(user)?;
    let row = sqlx::query("SELECT owner_id FROM problems WHERE id = ? LIMIT 1")
        .bind(id as i64)
        .fetch_optional(&state.db)
        .await
        .map_err(database_status)?;
    let owner_id: u64 = row
        .ok_or(StatusCode::NOT_FOUND)?
        .try_get("owner_id")
        .map_err(database_status)?;
    if can_manage(user, owner_id) {
        Ok(())
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

fn validate(input: &ProblemInput) -> Result<(), StatusCode> {
    let slug = input.slug.trim();
    if !(3..=80).contains(&slug.len())
        || !slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || !slug.as_bytes()[0].is_ascii_alphanumeric()
        || !slug.as_bytes()[slug.len() - 1].is_ascii_alphanumeric()
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input.title.trim().is_empty() || input.title.chars().count() > 180 {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input.statement_md.trim().is_empty() || input.statement_md.chars().count() > 100_000 {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input.input_description.trim().is_empty()
        || input.input_description.len() > 65_535
        || input.output_description.trim().is_empty()
        || input.output_description.len() > 65_535
        || input.constraints_md.trim().is_empty()
        || input.constraints_md.len() > 65_535
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if !matches!(
        input.difficulty.as_str(),
        "beginner" | "easy" | "medium" | "hard"
    ) || !matches!(effective_judge_mode(input), "leetcode" | "stdio")
        || !(100..=5_000).contains(&input.time_limit_ms)
        || !(32..=512).contains(&input.memory_limit_mb)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if effective_judge_mode(input) == "leetcode"
        && (input
            .driver_code
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
            || input
                .starter_code
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty())
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input
        .driver_code
        .as_ref()
        .is_some_and(|code| code.len() > 65_536)
        || input
            .starter_code
            .as_ref()
            .is_some_and(|code| code.len() > 65_536)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input.tags.len() > 30 || input.examples.len() > 20 || input.test_cases.len() > 100 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut unique_tags = HashSet::new();
    for tag in &input.tags {
        let tag = tag.trim();
        if tag.is_empty() || tag.chars().count() > 40 || !unique_tags.insert(tag.to_lowercase()) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }
    for example in &input.examples {
        if example.input.len() > 1_048_576
            || example.output.len() > 1_048_576
            || example
                .explanation
                .as_ref()
                .is_some_and(|text| text.len() > 10_000)
        {
            return Err(StatusCode::BAD_REQUEST);
        }
    }
    for test in &input.test_cases {
        if test.input.len() > 1_048_576 || test.expected_output.len() > 1_048_576 {
            return Err(StatusCode::BAD_REQUEST);
        }
    }
    Ok(())
}

fn database_status(error: sqlx::Error) -> StatusCode {
    if error
        .as_database_error()
        .is_some_and(|database_error| database_error.is_unique_violation())
    {
        StatusCode::CONFLICT
    } else {
        tracing::error!("Problem authoring database error: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    }
}

async fn save_children(
    tx: &mut Transaction<'_, MySql>,
    problem_id: u64,
    problem_version: u32,
    input: &ProblemInput,
) -> Result<(), sqlx::Error> {
    for tag in &input.tags {
        sqlx::query("INSERT INTO problem_tags (problem_id, tag) VALUES (?, ?)")
            .bind(problem_id as i64)
            .bind(tag.trim())
            .execute(&mut **tx)
            .await?;
    }
    for (index, example) in input.examples.iter().enumerate() {
        sqlx::query(
            "INSERT INTO problem_examples (problem_id, ordinal, input_text, output_text, explanation) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(problem_id as i64)
        .bind((index + 1) as i16)
        .bind(&example.input)
        .bind(&example.output)
        .bind(&example.explanation)
        .execute(&mut **tx)
        .await?;
    }
    for (index, test) in input.test_cases.iter().enumerate() {
        let ordinal = index + 1;
        let (input_file, output_file) = problem_files::write_test_case_files(
            problem_id,
            problem_version,
            ordinal,
            &test.input,
            &test.expected_output,
        )
        .map_err(sqlx::Error::Io)?;
        sqlx::query(
            "INSERT INTO test_cases (problem_id, problem_version, ordinal, input_file, output_file, input_text, expected_output, is_hidden, score) \
             VALUES (?, ?, ?, ?, ?, '', '', ?, ?)",
        )
        .bind(problem_id as i64)
        .bind(problem_version as i64)
        .bind(ordinal as i16)
        .bind(&input_file)
        .bind(&output_file)
        .bind(test.is_hidden)
        .bind(test.score as i64)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

fn sync_workspace_files(problem_id: u64, input: &ProblemInput) -> std::io::Result<()> {
    if let Some(driver_code) = &input.driver_code
        && !driver_code.trim().is_empty()
    {
        problem_files::save_workspace_file(problem_id, "main.cpp", driver_code)?;
    }
    if let Some(starter_code) = &input.starter_code
        && !starter_code.trim().is_empty()
    {
        problem_files::save_workspace_file(problem_id, "Solution.cpp", starter_code)?;
    }
    Ok(())
}

pub async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
) -> Result<Json<Vec<DraftSummary>>, StatusCode> {
    ensure_editor(&user)?;
    let rows = if user.role == "admin" {
        sqlx::query_as::<_, DraftSummary>(
            "SELECT id, slug, title, status, difficulty, version FROM problems ORDER BY updated_at DESC, id DESC ",
        )
        .fetch_all(&state.db)
        .await
    } else {
        sqlx::query_as::<_, DraftSummary>(
            "SELECT id, slug, title, status, difficulty, version FROM problems WHERE owner_id = ? ORDER BY updated_at DESC, id DESC ",
        )
        .bind(user.user_id as i64)
        .fetch_all(&state.db)
        .await
    }
    .map_err(database_status)?;
    Ok(Json(rows))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Json(input): Json<ProblemInput>,
) -> Result<(StatusCode, Json<DraftSummary>), StatusCode> {
    ensure_editor(&user)?;
    validate(&input)?;
    let judge_mode = effective_judge_mode(&input).to_owned();
    let mut tx = state.db.begin().await.map_err(database_status)?;
    let result = sqlx::query(
        "INSERT INTO problems (owner_id, slug, title, statement_md, input_description, output_description, \
         constraints_md, difficulty, time_limit_ms, memory_limit_mb, judge_mode) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(user.user_id as i64)
    .bind(input.slug.trim())
    .bind(input.title.trim())
    .bind(&input.statement_md)
    .bind(&input.input_description)
    .bind(&input.output_description)
    .bind(&input.constraints_md)
    .bind(&input.difficulty)
    .bind(input.time_limit_ms)
    .bind(input.memory_limit_mb)
    .bind(&judge_mode)
    .execute(&mut *tx)
    .await
    .map_err(database_status)?;
    let id = result.last_insert_id();
    if let Err(error) = save_children(&mut tx, id, 1, &input).await {
        let _ = tx.rollback().await;
        return Err(database_status(error));
    }
    if let Err(error) = sync_workspace_files(id, &input) {
        let _ = tx.rollback().await;
        tracing::error!(problem_id = id, %error, "Could not initialize problem workspace");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    tx.commit().await.map_err(database_status)?;
    Ok((
        StatusCode::CREATED,
        Json(DraftSummary {
            id,
            slug: input.slug,
            title: input.title,
            status: "draft".to_owned(),
            difficulty: input.difficulty,
            version: 1,
        }),
    ))
}

pub async fn get(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
) -> Result<Json<DraftDetail>, StatusCode> {
    ensure_editor(&user)?;
    let row = sqlx::query_as::<_, DraftRow>(
        "SELECT id, owner_id, slug, title, statement_md, input_description, output_description, constraints_md, difficulty, time_limit_ms, memory_limit_mb, judge_mode, status, version FROM problems WHERE id = ? LIMIT 1",
    )
    .bind(id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(database_status)?
    .ok_or(StatusCode::NOT_FOUND)?;
    if !can_manage(&user, row.owner_id) {
        return Err(StatusCode::NOT_FOUND);
    }

    let tags = sqlx::query("SELECT tag FROM problem_tags WHERE problem_id = ? ORDER BY tag")
        .bind(id as i64)
        .fetch_all(&state.db)
        .await
        .map_err(database_status)?
        .iter()
        .map(|item| item.try_get::<String, _>("tag"))
        .collect::<Result<Vec<_>, _>>()
        .map_err(database_status)?;
    let examples = sqlx::query_as::<_, ExampleInput>(
        "SELECT input_text AS `input`, output_text AS `output`, explanation \
         FROM problem_examples WHERE problem_id = ? ORDER BY ordinal",
    )
    .bind(id as i64)
    .fetch_all(&state.db)
    .await
    .map_err(database_status)?;
    let stored_tests = problem_files::load_test_cases(&state.db, id, Some(&row.slug), row.version)
        .await
        .map_err(database_status)?;
    let test_cases = stored_tests
        .into_iter()
        .map(|item| TestCaseInput {
            input: item.input,
            expected_output: item.expected_output,
            is_hidden: item.is_hidden,
            score: item.score,
            input_file: Some(item.input_file),
            output_file: Some(item.output_file),
        })
        .collect();
    let (driver_code, starter_code) =
        problem_files::read_workspace_files(id, Some(&row.slug)).unwrap_or_default();

    Ok(Json(DraftDetail {
        id: row.id,
        slug: row.slug,
        title: row.title,
        statement_md: row.statement_md,
        input_description: row.input_description,
        output_description: row.output_description,
        constraints_md: row.constraints_md,
        difficulty: row.difficulty,
        time_limit_ms: row.time_limit_ms,
        memory_limit_mb: row.memory_limit_mb,
        judge_mode: row.judge_mode,
        driver_code,
        starter_code,
        status: row.status,
        version: row.version,
        tags,
        examples,
        test_cases,
    }))
}

pub async fn update(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
    headers: HeaderMap,
    Json(input): Json<ProblemInput>,
) -> Result<Json<DraftSummary>, StatusCode> {
    ensure_editor(&user)?;
    validate(&input)?;
    let expected_version = headers
        .get("if-match")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim_matches('"').parse::<u32>())
        .transpose()
        .map_err(|_| StatusCode::BAD_REQUEST)?
        .ok_or(StatusCode::PRECONDITION_REQUIRED)?;

    let mut tx = state.db.begin().await.map_err(database_status)?;
    let existing =
        sqlx::query("SELECT owner_id, version, status FROM problems WHERE id = ? FOR UPDATE")
            .bind(id as i64)
            .fetch_optional(&mut *tx)
            .await
            .map_err(database_status)?
            .ok_or(StatusCode::NOT_FOUND)?;
    let owner_id: u64 = existing.try_get("owner_id").map_err(database_status)?;
    if !can_manage(&user, owner_id) {
        return Err(StatusCode::NOT_FOUND);
    }
    let old_version: u32 = existing.try_get("version").map_err(database_status)?;
    if old_version != expected_version {
        return Err(StatusCode::CONFLICT);
    }
    let status: String = existing.try_get("status").map_err(database_status)?;
    if status == "archived" {
        return Err(StatusCode::CONFLICT);
    }
    let new_version = old_version + 1;

    let judge_mode = effective_judge_mode(&input).to_owned();
    sqlx::query(
        "UPDATE problems SET slug = ?, title = ?, statement_md = ?, input_description = ?, output_description = ?, \
         constraints_md = ?, difficulty = ?, time_limit_ms = ?, memory_limit_mb = ?, judge_mode = ?, version = ? \
         WHERE id = ?",
    )
    .bind(input.slug.trim())
    .bind(input.title.trim())
    .bind(&input.statement_md)
    .bind(&input.input_description)
    .bind(&input.output_description)
    .bind(&input.constraints_md)
    .bind(&input.difficulty)
    .bind(input.time_limit_ms)
    .bind(input.memory_limit_mb)
    .bind(&judge_mode)
    .bind(new_version as i64)
    .bind(id as i64)
    .execute(&mut *tx)
    .await
    .map_err(database_status)?;
    sqlx::query("DELETE FROM problem_tags WHERE problem_id = ?")
        .bind(id as i64)
        .execute(&mut *tx)
        .await
        .map_err(database_status)?;
    sqlx::query("DELETE FROM problem_examples WHERE problem_id = ?")
        .bind(id as i64)
        .execute(&mut *tx)
        .await
        .map_err(database_status)?;
    sqlx::query("DELETE FROM test_cases WHERE problem_id = ? AND problem_version = ?")
        .bind(id as i64)
        .bind(new_version as i64)
        .execute(&mut *tx)
        .await
        .map_err(database_status)?;
    // Với bài đã xuất bản, giữ nguyên bộ test phiên bản cũ để các submission
    // trước đó tiếp tục được chấm theo đúng dữ liệu lúc nộp.
    if status == "draft" {
        sqlx::query("DELETE FROM test_cases WHERE problem_id = ? AND problem_version <> ?")
            .bind(id as i64)
            .bind(new_version as i64)
            .execute(&mut *tx)
            .await
            .map_err(database_status)?;
        problem_files::remove_version_tests(id, old_version);
    }
    save_children(&mut tx, id, new_version, &input)
        .await
        .map_err(database_status)?;
    tx.commit().await.map_err(database_status)?;
    if let Err(error) = sync_workspace_files(id, &input) {
        tracing::warn!(problem_id = id, %error, "Could not sync problem workspace");
    }

    Ok(Json(DraftSummary {
        id,
        slug: input.slug,
        title: input.title,
        status,
        difficulty: input.difficulty,
        version: new_version,
    }))
}

pub async fn archive(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
) -> Result<StatusCode, StatusCode> {
    ensure_editor(&user)?;
    let row = sqlx::query("SELECT owner_id FROM problems WHERE id = ? LIMIT 1")
        .bind(id as i64)
        .fetch_optional(&state.db)
        .await
        .map_err(database_status)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let owner_id: u64 = row.try_get("owner_id").map_err(database_status)?;
    if !can_manage(&user, owner_id) {
        return Err(StatusCode::NOT_FOUND);
    }
    sqlx::query("UPDATE problems SET status = 'archived', version = version + 1 WHERE id = ?")
        .bind(id as i64)
        .execute(&state.db)
        .await
        .map_err(database_status)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
) -> Result<StatusCode, StatusCode> {
    ensure_editor(&user)?;
    let mut tx = state.db.begin().await.map_err(database_status)?;
    let row = sqlx::query("SELECT owner_id FROM problems WHERE id = ? FOR UPDATE")
        .bind(id as i64)
        .fetch_optional(&mut *tx)
        .await
        .map_err(database_status)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let owner_id: u64 = row.try_get("owner_id").map_err(database_status)?;
    if !can_manage(&user, owner_id) {
        tx.rollback().await.map_err(database_status)?;
        return Err(StatusCode::NOT_FOUND);
    }

    let has_submissions: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM submissions WHERE problem_id = ?)")
            .bind(id as i64)
            .fetch_one(&mut *tx)
            .await
            .map_err(database_status)?;
    if has_submissions {
        tx.rollback().await.map_err(database_status)?;
        return Err(StatusCode::CONFLICT);
    }

    sqlx::query("DELETE FROM problems WHERE id = ?")
        .bind(id as i64)
        .execute(&mut *tx)
        .await
        .map_err(database_status)?;
    tx.commit().await.map_err(database_status)?;

    if let Err(error) = problem_files::remove_workspace(id) {
        tracing::warn!(problem_id = id, %error, "Could not remove deleted problem workspace");
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn publish(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
) -> Result<Json<DraftSummary>, StatusCode> {
    ensure_editor(&user)?;
    let mut tx = state.db.begin().await.map_err(database_status)?;
    let row = sqlx::query(
        "SELECT owner_id, slug, title, difficulty, version, status, statement_md, input_description, \
         output_description, constraints_md FROM problems WHERE id = ? FOR UPDATE",
    )
    .bind(id as i64)
    .fetch_optional(&mut *tx)
    .await
    .map_err(database_status)?
    .ok_or(StatusCode::NOT_FOUND)?;
    let owner_id: u64 = row.try_get("owner_id").map_err(database_status)?;
    if !can_manage(&user, owner_id) {
        return Err(StatusCode::NOT_FOUND);
    }
    let statement: String = row.try_get("statement_md").map_err(database_status)?;
    let input_description: String = row.try_get("input_description").map_err(database_status)?;
    let output_description: String = row.try_get("output_description").map_err(database_status)?;
    let constraints: String = row.try_get("constraints_md").map_err(database_status)?;
    if statement.trim().is_empty()
        || input_description.trim().is_empty()
        || output_description.trim().is_empty()
        || constraints.trim().is_empty()
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let example_count: i64 = sqlx::query(
        "SELECT COUNT(*) AS total FROM problem_examples WHERE problem_id = ? \
         AND TRIM(input_text) <> '' AND TRIM(output_text) <> ''",
    )
    .bind(id as i64)
    .fetch_one(&mut *tx)
    .await
    .map_err(database_status)?
    .try_get("total")
    .map_err(database_status)?;
    let slug: String = row.try_get("slug").map_err(database_status)?;
    let version: u32 = row.try_get("version").map_err(database_status)?;
    tx.commit().await.map_err(database_status)?;
    let tests = problem_files::load_test_cases(&state.db, id, Some(&slug), version)
        .await
        .map_err(database_status)?;
    let has_hidden_test = tests.iter().any(|test| {
        test.is_hidden && !test.input.trim().is_empty() && !test.expected_output.trim().is_empty()
    });
    if example_count < 1 || !has_hidden_test {
        return Err(StatusCode::BAD_REQUEST);
    }

    sqlx::query(
        "UPDATE problems SET status = 'published', published_at = COALESCE(published_at, CURRENT_TIMESTAMP(3)) \
         WHERE id = ?",
    )
    .bind(id as i64)
    .execute(&state.db)
    .await
    .map_err(database_status)?;

    Ok(Json(DraftSummary {
        id,
        slug: row.try_get("slug").map_err(database_status)?,
        title: row.try_get("title").map_err(database_status)?,
        status: "published".to_owned(),
        difficulty: row.try_get("difficulty").map_err(database_status)?,
        version: row.try_get("version").map_err(database_status)?,
    }))
}

#[derive(Serialize)]
pub(crate) struct WorkspaceFiles {
    pub main_cpp: String,
    pub solution_cpp: String,
}

#[derive(Deserialize)]
pub(crate) struct WorkspaceSave {
    pub content: String,
}

#[derive(Deserialize)]
pub(crate) struct WorkspaceRunRequest {
    pub input: String,
}

#[derive(Serialize)]
pub(crate) struct WorkspaceRunResult {
    pub kind: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

pub async fn workspace_get(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
) -> Result<Json<WorkspaceFiles>, StatusCode> {
    check_workspace_access(&state, &user, id).await?;
    let (main_cpp, solution_cpp) = problem_files::read_workspace_files(id, None)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(WorkspaceFiles {
        main_cpp,
        solution_cpp,
    }))
}

pub async fn workspace_save(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path((id, file)): Path<(u64, String)>,
    Json(input): Json<WorkspaceSave>,
) -> Result<StatusCode, StatusCode> {
    check_workspace_access(&state, &user, id).await?;
    if input.content.len() > 65_536 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let name = match file.as_str() {
        "main.cpp" => "main.cpp",
        "Solution.cpp" => "Solution.cpp",
        _ => return Err(StatusCode::NOT_FOUND),
    };
    problem_files::save_workspace_file(id, name, &input.content)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn workspace_run(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<u64>,
    Json(input): Json<WorkspaceRunRequest>,
) -> Result<Json<WorkspaceRunResult>, (StatusCode, Json<WorkspaceRunResult>)> {
    let error = |status, kind: &str, message: &str| {
        (
            status,
            Json(WorkspaceRunResult {
                kind: kind.to_owned(),
                stdout: String::new(),
                stderr: message.to_owned(),
                exit_code: None,
            }),
        )
    };
    check_workspace_access(&state, &user, id)
        .await
        .map_err(|status| error(status, "error", "Workspace access denied"))?;
    if input.input.len() > 65_536 {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "error",
            "Input is limited to 64 KiB",
        ));
    }
    let dir = problem_files::ensure_workspace(id, None).map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Could not initialize workspace",
        )
    })?;
    let image = std::env::var("JUDGE_CPP_IMAGE").unwrap_or_else(|_| "gcc:14".to_owned());
    if image.is_empty()
        || !image
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._/:@-".contains(&b))
    {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "error",
            "Invalid JUDGE_CPP_IMAGE setting",
        ));
    }
    let mount = format!("type=bind,src={},dst=/workspace,readonly", dir.display());
    let script = r#"ulimit -f 128; g++ -std=c++17 -O2 -pipe -I/workspace /workspace/main.cpp -o /tmp/program >/tmp/compile.log 2>&1; code=$?; if [ $code -ne 0 ]; then cat /tmp/compile.log; exit 10; fi; timeout 3s /tmp/program >/tmp/output.log 2>/tmp/runtime.log; code=$?; cat /tmp/output.log; cat /tmp/runtime.log >&2; exit $code"#;
    let mut child = Command::new("docker")
        .args([
            "run",
            "--rm",
            "-i",
            "--network=none",
            "--memory=128m",
            "--cpus=1",
            "--pids-limit=32",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user=65534:65534",
            "--tmpfs=/tmp:rw,nosuid,nodev,size=16m",
            "--mount",
        ])
        .arg(mount)
        .args(["--workdir=/tmp", image.as_str(), "sh", "-lc", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| {
            error(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "Docker is unavailable. Start Docker Desktop and make the C++ image available.",
            )
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.input.as_bytes()).await.map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "error",
                "Could not send input to the container",
            )
        })?;
    }
    let output = timeout(Duration::from_secs(15), child.wait_with_output())
        .await
        .map_err(|_| {
            error(
                StatusCode::GATEWAY_TIMEOUT,
                "time_limit",
                "Execution exceeded the 15 second limit",
            )
        })?
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "error",
                "Could not read container result",
            )
        })?;
    let exit_code = output.status.code();
    let kind = match exit_code {
        Some(0) => "success",
        Some(10) => "compile_error",
        Some(124) => "time_limit",
        Some(_) | None => "runtime_error",
    };
    Ok(Json(WorkspaceRunResult {
        kind: kind.to_owned(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code,
    }))
}
