use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{Json, extract::{State, Extension}, http::StatusCode};

use crate::{
    models::auth::{
        ChangePasswordRequest, LoginRequest, LoginResponse, LoginUser, MeResponse, MeUser,
        RefreshRequest, RefreshResponse, RegisterRequest, RegisterResponse, UpdateProfileRequest,
    },
    services::{audit, token, auth::AuthUser},
    state::AppState,
};

pub async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<RegisterResponse>), StatusCode> {
    let email = input.email.trim().to_lowercase();
    let display_name = input.display_name.trim().to_owned();

    if email.len() > 254 || !email.contains('@') {
        return Err(StatusCode::BAD_REQUEST);
    }
    if input.password.chars().count() < 12 || input.password.len() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }
    if display_name.is_empty() || display_name.chars().count() > 80 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Chỉ lưu mật khẩu đã băm; Argon2 tự tạo salt ngẫu nhiên.
    let password_hash = Argon2::default()
        .hash_password(input.password.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    let result =
        sqlx::query("INSERT INTO users (email, password_hash, display_name) VALUES (?, ?, ?)")
            .bind(&email)
            .bind(password_hash)
            .bind(&display_name)
            .execute(&state.db)
            .await;

    let result = match result {
        Ok(result) => result,
        Err(error)
            if error
                .as_database_error()
                .is_some_and(|database_error| database_error.is_unique_violation()) =>
        {
            // Log failed registration
            let _ = audit::log_register_failed(&state.db, &email, "email_exists", None).await;
            return Err(StatusCode::CONFLICT);
        }
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let user_id = result.last_insert_id();

    // Log successful registration
    let _ = audit::log_register(&state.db, user_id, None).await;

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse {
            id: user_id,
            email,
            display_name,
            role: "learner".to_owned(),
        }),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let email = input.email.trim().to_lowercase();
    let user = sqlx::query_as::<_, LoginUser>(
        "SELECT id, email, display_name, password_hash, role, status FROM users WHERE email = ? LIMIT 1",
    )
    .bind(email)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .filter(|user| user.status == "active")
    .ok_or(StatusCode::UNAUTHORIZED)?;

    let password_hash =
        PasswordHash::new(&user.password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if Argon2::default()
        .verify_password(input.password.as_bytes(), &password_hash)
        .is_err()
    {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let access_token = token::create_access_token(user.id, &user.role, &state.jwt_secret)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Tạo refresh token
    let (refresh_token, _, _, refresh_expires_at) = token::create_refresh_token(&state.db, user.id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let refresh_expires_in = (refresh_expires_at - chrono::Utc::now()).num_seconds().max(0) as u64;

    // Log login
    let _ = audit::log_login(&state.db, user.id, None).await;

    Ok(Json(LoginResponse {
        access_token,
        token_type: "Bearer",
        expires_in: 3600,
        refresh_token,
        refresh_expires_in,
        user: RegisterResponse {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            role: user.role,
        },
    }))
}

/// Refresh access token bằng refresh token (rotation)
pub async fn refresh(
    State(state): State<AppState>,
    Json(input): Json<RefreshRequest>,
) -> Result<Json<RefreshResponse>, StatusCode> {
    let refresh_token = input.refresh_token.trim();

    // Verify refresh token
    let (user_id, family_id) = token::verify_refresh_token(&state.db, refresh_token)
        .await
        .map_err(|e| {
            if matches!(e, sqlx::Error::RowNotFound) {
                StatusCode::UNAUTHORIZED
            } else {
                tracing::error!("Refresh token verify error: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            }
        })?;

    // Kiểm tra user còn active
    let user = sqlx::query_as::<_, MeUser>(
        "SELECT id, email, display_name, role, status FROM users WHERE id = ? LIMIT 1",
    )
    .bind(user_id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .filter(|u| u.status == "active")
    .ok_or(StatusCode::UNAUTHORIZED)?;

    // Rotate refresh token (revoke cũ, tạo mới cùng family)
    let (new_refresh_token, new_refresh_expires_at) =
        token::rotate_refresh_token(&state.db, user_id, family_id)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Tạo access token mới
    let access_token = token::create_access_token(user.id, &user.role, &state.jwt_secret)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let refresh_expires_in = (new_refresh_expires_at - chrono::Utc::now()).num_seconds().max(0) as u64;

    // Log refresh
    let _ = audit::log_refresh(&state.db, user.id, None).await;

    Ok(Json(RefreshResponse {
        access_token,
        token_type: "Bearer",
        expires_in: 3600,
        refresh_token: new_refresh_token,
        refresh_expires_in,
    }))
}

/// Logout: revoke refresh token hiện tại
pub async fn logout(
    State(state): State<AppState>,
    Json(input): Json<RefreshRequest>,
) -> Result<StatusCode, StatusCode> {
    let refresh_token = input.refresh_token.trim();

    // Hash token để tìm và revoke
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(refresh_token.as_bytes());
    let token_hash: [u8; 32] = hasher.finalize().into();

    let revoked = token::revoke_refresh_token(&state.db, token_hash)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Nếu không tìm thấy token (đã revoke/expired), vẫn trả 204 để không leak info
    if !revoked {
        return Ok(StatusCode::NO_CONTENT);
    }

    // Log logout (cần user_id, lấy từ token trước khi revoke - đã làm ở verify_refresh_token)
    // Ở đây không có user_id dễ dàng, skip log hoặc thêm logic lấy user_id từ token_hash
    // Đơn giản: log với user_id = 0 (unknown)
    let _ = audit::log_audit(&state.db, None, "logout", "user", 0, None, None).await;

    Ok(StatusCode::NO_CONTENT)
}

/// Lấy thông tin user hiện tại từ access token
#[axum::debug_handler]
pub async fn me(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<MeResponse>, StatusCode> {
    let user = sqlx::query_as::<_, MeUser>(
        "SELECT id, email, display_name, role, status FROM users WHERE id = ? LIMIT 1",
    )
    .bind(auth_user.user_id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    if user.status != "active" {
        return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(Json(MeResponse {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        role: user.role,
    }))
}

/// Cập nhật thông tin profile (tên hiển thị)
#[axum::debug_handler]
pub async fn update_profile(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(input): Json<UpdateProfileRequest>,
) -> Result<Json<MeResponse>, StatusCode> {
    let display_name = input.display_name.trim().to_owned();

    if display_name.is_empty() || display_name.chars().count() > 80 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let result = sqlx::query("UPDATE users SET display_name = ?, updated_at = CURRENT_TIMESTAMP(3) WHERE id = ?")
        .bind(&display_name)
        .bind(auth_user.user_id as i64)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    // Log audit
    let _ = audit::log_audit(&state.db, Some(auth_user.user_id), "update_profile", "user", auth_user.user_id, None, None).await;

    // Trả về thông tin mới
    let user = sqlx::query_as::<_, MeUser>(
        "SELECT id, email, display_name, role, status FROM users WHERE id = ? LIMIT 1",
    )
    .bind(auth_user.user_id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(MeResponse {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        role: user.role,
    }))
}

/// Đổi mật khẩu
#[axum::debug_handler]
pub async fn change_password(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(input): Json<ChangePasswordRequest>,
) -> Result<StatusCode, StatusCode> {
    let current_password = input.current_password;
    let new_password = input.new_password;

    // Validate new password
    if new_password.chars().count() < 12 || new_password.len() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }
    if current_password == new_password {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Lấy user hiện tại
    let user = sqlx::query_as::<_, LoginUser>(
        "SELECT id, email, display_name, password_hash, role, status FROM users WHERE id = ? LIMIT 1",
    )
    .bind(auth_user.user_id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    if user.status != "active" {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Verify current password
    let password_hash = PasswordHash::new(&user.password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if Argon2::default()
        .verify_password(current_password.as_bytes(), &password_hash)
        .is_err()
    {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Hash new password
    let new_password_hash = Argon2::default()
        .hash_password(new_password.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    // Update password
    sqlx::query("UPDATE users SET password_hash = ?, updated_at = CURRENT_TIMESTAMP(3) WHERE id = ?")
        .bind(new_password_hash)
        .bind(auth_user.user_id as i64)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Revoke all refresh tokens (force re-login on other devices)
    let _ = token::revoke_all_refresh_tokens(&state.db, auth_user.user_id).await;

    // Log audit
    let _ = audit::log_audit(&state.db, Some(auth_user.user_id), "change_password", "user", auth_user.user_id, None, None).await;

    Ok(StatusCode::NO_CONTENT)
}

/// Đăng xuất khỏi tất cả thiết bị (revoke all refresh tokens)
#[axum::debug_handler]
pub async fn logout_all(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<StatusCode, StatusCode> {
    let _ = token::revoke_all_refresh_tokens(&state.db, auth_user.user_id).await;

    // Log audit
    let _ = audit::log_audit(&state.db, Some(auth_user.user_id), "logout_all", "user", auth_user.user_id, None, None).await;

    Ok(StatusCode::NO_CONTENT)
}
