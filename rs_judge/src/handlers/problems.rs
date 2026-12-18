use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row};

use crate::state::AppState;

const MAX_PAGE_SIZE: u64 = 100;
const DEFAULT_PAGE_SIZE: u64 = 20;

#[derive(Deserialize)]
pub struct ProblemFilters {
    q: Option<String>,
    difficulty: Option<String>,
    tag: Option<String>,
    page: Option<u64>,
    page_size: Option<u64>,
}

#[derive(FromRow)]
struct ProblemListRow {
    id: u64,
    slug: String,
    title: String,
    difficulty: String,
    tags: Option<String>,
}

#[derive(Serialize)]
struct ProblemSummary {
    id: u64,
    slug: String,
    title: String,
    difficulty: String,
    tags: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct ProblemPage {
    items: Vec<ProblemSummary>,
    page: u64,
    page_size: u64,
    total: u64,
}

#[derive(FromRow)]
struct ProblemDetailRow {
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
}

#[derive(Serialize)]
struct Example {
    input: String,
    output: String,
    explanation: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct ProblemDetail {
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
    starter_code: String,
    tags: Vec<String>,
    examples: Vec<Example>,
}

fn valid_difficulty(value: &str) -> bool {
    matches!(value, "beginner" | "easy" | "medium" | "hard")
}

pub async fn list(
    State(state): State<AppState>,
    Query(filters): Query<ProblemFilters>,
) -> Result<Json<ProblemPage>, StatusCode> {
    let query = filters.q.unwrap_or_default().trim().to_owned();
    let difficulty = filters.difficulty.unwrap_or_default().trim().to_owned();
    let tag = filters.tag.unwrap_or_default().trim().to_owned();
    if query.chars().count() > 100 || tag.chars().count() > 40 {
        return Err(StatusCode::BAD_REQUEST);
    }
    if !difficulty.is_empty() && !valid_difficulty(&difficulty) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let page = filters.page.unwrap_or(1).max(1);
    let page_size = filters
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let offset = page
        .saturating_sub(1)
        .saturating_mul(page_size)
        .min(i64::MAX as u64);

    let total: i64 = sqlx::query(
        "SELECT COUNT(*) AS total FROM problems p \
         WHERE p.status = 'published' \
         AND (? = '' OR p.difficulty = ?) \
         AND (? = '' OR p.title LIKE CONCAT('%', ?, '%') OR p.slug LIKE CONCAT('%', ?, '%')) \
         AND (? = '' OR EXISTS (SELECT 1 FROM problem_tags pt WHERE pt.problem_id = p.id AND pt.tag = ?))",
    )
    .bind(&difficulty)
    .bind(&difficulty)
    .bind(&query)
    .bind(&query)
    .bind(&query)
    .bind(&tag)
    .bind(&tag)
    .fetch_one(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not count published problems: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .try_get("total")
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rows = sqlx::query_as::<_, ProblemListRow>(
        "SELECT p.id, p.slug, p.title, p.difficulty, \
         GROUP_CONCAT(pt.tag ORDER BY pt.tag SEPARATOR ',') AS tags \
         FROM problems p LEFT JOIN problem_tags pt ON pt.problem_id = p.id \
         WHERE p.status = 'published' \
         AND (? = '' OR p.difficulty = ?) \
         AND (? = '' OR p.title LIKE CONCAT('%', ?, '%') OR p.slug LIKE CONCAT('%', ?, '%')) \
         AND (? = '' OR EXISTS (SELECT 1 FROM problem_tags ft WHERE ft.problem_id = p.id AND ft.tag = ?)) \
         GROUP BY p.id, p.slug, p.title, p.difficulty \
         ORDER BY p.published_at DESC, p.id DESC LIMIT ? OFFSET ?",
    )
    .bind(&difficulty)
    .bind(&difficulty)
    .bind(&query)
    .bind(&query)
    .bind(&query)
    .bind(&tag)
    .bind(&tag)
    .bind(page_size as i64)
    .bind(offset as i64)
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not list published problems: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let items = rows
        .into_iter()
        .map(|row| ProblemSummary {
            id: row.id,
            slug: row.slug,
            title: row.title,
            difficulty: row.difficulty,
            tags: row
                .tags
                .map(|tags| tags.split(',').map(str::to_owned).collect())
                .unwrap_or_default(),
        })
        .collect();

    Ok(Json(ProblemPage {
        items,
        page,
        page_size,
        total: total.max(0) as u64,
    }))
}

pub async fn detail(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<ProblemDetail>, StatusCode> {
    let problem = sqlx::query_as::<_, ProblemDetailRow>(
        "SELECT id, slug, title, statement_md, input_description, output_description, \
         constraints_md, difficulty, time_limit_ms, memory_limit_mb, judge_mode \
         FROM problems WHERE slug = ? AND status = 'published' LIMIT 1",
    )
    .bind(slug)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not load published problem: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .ok_or(StatusCode::NOT_FOUND)?;

    let tag_rows = sqlx::query("SELECT tag FROM problem_tags WHERE problem_id = ? ORDER BY tag")
        .bind(problem.id as i64)
        .fetch_all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let tags = tag_rows
        .iter()
        .map(|row| row.try_get::<String, _>("tag"))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let example_rows = sqlx::query(
        "SELECT input_text, output_text, explanation FROM problem_examples \
         WHERE problem_id = ? ORDER BY ordinal",
    )
    .bind(problem.id as i64)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let examples = example_rows
        .iter()
        .map(|row| {
            Ok(Example {
                input: row.try_get("input_text")?,
                output: row.try_get("output_text")?,
                explanation: row.try_get("explanation")?,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let starter_code = crate::services::problem_files::starter_code_for_problem(
        problem.id,
        &problem.slug,
        &problem.judge_mode,
    );

    Ok(Json(ProblemDetail {
        id: problem.id,
        slug: problem.slug,
        title: problem.title,
        statement_md: problem.statement_md,
        input_description: problem.input_description,
        output_description: problem.output_description,
        constraints_md: problem.constraints_md,
        difficulty: problem.difficulty,
        time_limit_ms: problem.time_limit_ms,
        memory_limit_mb: problem.memory_limit_mb,
        judge_mode: problem.judge_mode,
        starter_code,
        tags,
        examples,
    }))
}
