use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::{services::auth::AuthUser, state::AppState};

const MAX_PAGE_SIZE: u32 = 100;
const ROOT_ACCOUNT_EMAIL: &str = "tunglt.25itb@vku.udn.vn";

#[derive(Deserialize)]
pub struct UserListQuery {
    #[serde(default = "default_page")]
    page: u32,
    #[serde(default = "default_page_size")]
    per_page: u32,
    q: Option<String>,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    25
}

#[derive(Serialize, FromRow)]
struct UserRecord {
    id: u64,
    email: String,
    display_name: String,
    role: String,
    status: String,
    created_at: String,
}

#[derive(Serialize)]
pub(crate) struct ManagedUser {
    #[serde(flatten)]
    user: UserRecord,
    is_root: bool,
}

impl From<UserRecord> for ManagedUser {
    fn from(user: UserRecord) -> Self {
        let is_root = user.email.eq_ignore_ascii_case(ROOT_ACCOUNT_EMAIL);
        Self { user, is_root }
    }
}

#[derive(Serialize)]
pub struct UserListResponse {
    users: Vec<ManagedUser>,
    page: u32,
    per_page: u32,
    total: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateUserRequest {
    role: Option<String>,
    status: Option<String>,
}

#[derive(FromRow)]
struct AdminState {
    role: String,
    status: String,
}

#[derive(FromRow)]
struct TargetUserState {
    email: String,
    role: String,
    status: String,
}

fn database_error(error: sqlx::Error) -> StatusCode {
    tracing::error!("Lỗi database khi quản lý tài khoản: {error}");
    StatusCode::INTERNAL_SERVER_ERROR
}

fn account_count(count: i64) -> Result<u64, StatusCode> {
    u64::try_from(count).map_err(|_| {
        tracing::error!("Database trả về số lượng tài khoản âm");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn ensure_admin(state: &AppState, user: &AuthUser) -> Result<(), StatusCode> {
    let current = sqlx::query_as::<_, AdminState>(
        "SELECT role, status FROM users WHERE id = ? LIMIT 1",
    )
    .bind(i64::try_from(user.user_id).map_err(|_| StatusCode::UNAUTHORIZED)?)
    .fetch_optional(&state.db)
    .await
    .map_err(database_error)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    if current.status != "active" {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if current.role != "admin" {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(())
}

pub async fn list(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Query(query): Query<UserListQuery>,
) -> Result<Json<UserListResponse>, StatusCode> {
    ensure_admin(&state, &auth_user).await?;

    if query.page == 0 || !(1..=MAX_PAGE_SIZE).contains(&query.per_page) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let search = query.q.map(|value| value.trim().to_owned());
    if search
        .as_ref()
        .is_some_and(|value| value.chars().count() > 100)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let search = search.filter(|value| !value.is_empty());

    let offset = i64::from(query.page - 1) * i64::from(query.per_page);
    let limit = i64::from(query.per_page);
    let (total, users) = if let Some(search) = search {
        let pattern = format!("%{search}%");
        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM users WHERE email LIKE ? OR display_name LIKE ?",
        )
        .bind(&pattern)
        .bind(&pattern)
        .fetch_one(&state.db)
        .await
        .map_err(database_error)?;
        let total = account_count(total)?;

        let users = sqlx::query_as::<_, UserRecord>(
            "SELECT id, email, display_name, role, status, \
             DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at \
             FROM users WHERE email LIKE ? OR display_name LIKE ? \
             ORDER BY id DESC LIMIT ? OFFSET ?",
        )
        .bind(&pattern)
        .bind(&pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .map_err(database_error)?;
        (total, users)
    } else {
        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&state.db)
            .await
            .map_err(database_error)?;
        let total = account_count(total)?;
        let users = sqlx::query_as::<_, UserRecord>(
            "SELECT id, email, display_name, role, status, \
             DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at \
             FROM users ORDER BY id DESC LIMIT ? OFFSET ?",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .map_err(database_error)?;
        (total, users)
    };

    Ok(Json(UserListResponse {
        users: users.into_iter().map(ManagedUser::from).collect(),
        page: query.page,
        per_page: query.per_page,
        total,
    }))
}

pub async fn update(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(user_id): Path<u64>,
    Json(input): Json<UpdateUserRequest>,
) -> Result<Json<ManagedUser>, StatusCode> {
    ensure_admin(&state, &auth_user).await?;
    if user_id == auth_user.user_id {
        return Err(StatusCode::CONFLICT);
    }
    let user_id = i64::try_from(user_id).map_err(|_| StatusCode::BAD_REQUEST)?;
    let actor_id = i64::try_from(auth_user.user_id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    if input.role.is_none() && input.status.is_none() {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input
        .role
        .as_deref()
        .is_some_and(|role| !matches!(role, "learner" | "editor" | "admin"))
        || input
            .status
            .as_deref()
            .is_some_and(|status| !matches!(status, "active" | "disabled"))
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut tx = state.db.begin().await.map_err(database_error)?;

    // Khóa các admin đang hoạt động theo thứ tự ổn định để tránh đồng thời
    // vô hiệu hóa quản trị viên cuối cùng.
    let active_admin_ids = sqlx::query_scalar::<_, u64>(
        "SELECT id FROM users WHERE role = 'admin' AND status = 'active' \
         ORDER BY id FOR UPDATE",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(database_error)?;
    if !active_admin_ids.contains(&auth_user.user_id) {
        return Err(StatusCode::FORBIDDEN);
    }

    let current = sqlx::query_as::<_, TargetUserState>(
        "SELECT email, role, status FROM users WHERE id = ? LIMIT 1 FOR UPDATE",
    )
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(database_error)?
    .ok_or(StatusCode::NOT_FOUND)?;
    if current.email.eq_ignore_ascii_case(ROOT_ACCOUNT_EMAIL) {
        return Err(StatusCode::CONFLICT);
    }
    let role = input.role.unwrap_or_else(|| current.role.clone());
    let status = input.status.unwrap_or_else(|| current.status.clone());

    let removing_active_admin = current.role == "admin"
        && current.status == "active"
        && (role != "admin" || status != "active");
    if removing_active_admin && active_admin_ids.len() <= 1 {
        return Err(StatusCode::CONFLICT);
    }

    sqlx::query(
        "UPDATE users SET role = ?, status = ?, updated_at = CURRENT_TIMESTAMP(3) WHERE id = ?",
    )
    .bind(&role)
    .bind(&status)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .map_err(database_error)?;

    let metadata = serde_json::json!({
        "previous_role": current.role,
        "role": role,
        "previous_status": current.status,
        "status": status,
    });
    sqlx::query(
        "INSERT INTO audit_logs \
         (actor_user_id, action, entity_type, entity_id, metadata) \
         VALUES (?, 'admin_update_user', 'user', ?, ?)",
    )
    .bind(actor_id)
    .bind(user_id)
    .bind(metadata.to_string())
    .execute(&mut *tx)
    .await
    .map_err(database_error)?;

    let updated = sqlx::query_as::<_, UserRecord>(
        "SELECT id, email, display_name, role, status, \
         DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at \
         FROM users WHERE id = ? LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(database_error)?;

    tx.commit().await.map_err(database_error)?;
    Ok(Json(ManagedUser::from(updated)))
}
