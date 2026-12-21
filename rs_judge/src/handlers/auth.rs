use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{
    Extension, Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::{
    models::auth::{
        ChangePasswordRequest, LoginRequest, LoginResponse, LoginUser, MeResponse, MeUser,
        RefreshResponse, RegisterRequest, RegisterResponse, UpdateProfileRequest,
    },
    services::{audit, auth::AuthUser, token},
    state::AppState,
};

const REFRESH_COOKIE: &str = "algohub_refresh";
const REFRESH_COOKIE_PATH: &str = "/api/v1/auth";
const REFRESH_TOKEN_LIFETIME_SECONDS: u64 = 60 * 60 * 24 * 30;

fn refresh_cookie(token: &str, max_age: u64) -> Result<HeaderValue, StatusCode> {
    HeaderValue::from_str(&format!(
        "{REFRESH_COOKIE}={token}; Path={REFRESH_COOKIE_PATH}; Max-Age={max_age}; HttpOnly; Secure; SameSite=Strict"
    ))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn cleared_refresh_cookie() -> HeaderValue {
    HeaderValue::from_static(
        "algohub_refresh=; Path=/api/v1/auth; Max-Age=0; HttpOnly; Secure; SameSite=Strict",
    )
}

fn refresh_token_from_cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find_map(|(name, value)| (name == REFRESH_COOKIE).then(|| value.to_owned()))
}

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
) -> Result<Response, StatusCode> {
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
    let (refresh_token, _, _, _) = token::create_refresh_token(&state.db, user.id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Log login
    let _ = audit::log_login(&state.db, user.id, None).await;

    let mut response = Json(LoginResponse {
        access_token,
        token_type: "Bearer",
        expires_in: 3600,
        user: RegisterResponse {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            role: user.role,
        },
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        refresh_cookie(&refresh_token, REFRESH_TOKEN_LIFETIME_SECONDS)?,
    );
    Ok(response)
}

/// Refresh access token bằng refresh token (rotation)
pub async fn refresh(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let refresh_token = refresh_token_from_cookie(&headers).ok_or(StatusCode::UNAUTHORIZED)?;

    // Verify refresh token
    let (user_id, family_id, token_id) = token::verify_refresh_token(&state.db, &refresh_token)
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
        "SELECT id, email, display_name, role, status, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at FROM users WHERE id = ? LIMIT 1",
    )
    .bind(user_id as i64)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .filter(|u| u.status == "active")
    .ok_or(StatusCode::UNAUTHORIZED)?;

    // Rotate refresh token (revoke cũ, tạo mới cùng family)
    let (new_refresh_token, _) =
        token::rotate_refresh_token(&state.db, user_id, family_id, token_id)
            .await
            .map_err(|error| {
                if matches!(error, sqlx::Error::RowNotFound) {
                    StatusCode::UNAUTHORIZED
                } else {
                    tracing::error!("Refresh token rotation failed: {error}");
                    StatusCode::INTERNAL_SERVER_ERROR
                }
            })?;

    // Tạo access token mới
    let access_token = token::create_access_token(user.id, &user.role, &state.jwt_secret)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Log refresh
    let _ = audit::log_refresh(&state.db, user.id, None).await;

    let mut response = Json(RefreshResponse {
        access_token,
        token_type: "Bearer",
        expires_in: 3600,
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        refresh_cookie(&new_refresh_token, REFRESH_TOKEN_LIFETIME_SECONDS)?,
    );
    Ok(response)
}

/// Logout: revoke refresh token hiện tại
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    if let Some(refresh_token) = refresh_token_from_cookie(&headers) {
        let token_hash = token::hash_refresh_token(&refresh_token);
        let revoked = token::revoke_refresh_token(&state.db, token_hash)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if revoked {
            // Không ghi token hoặc thông tin xác thực vào audit log.
            let _ = audit::log_audit(&state.db, None, "logout", "user", 0, None, None).await;
        }
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, cleared_refresh_cookie());
    Ok(response)
}

/// Lấy thông tin user hiện tại từ access token
#[axum::debug_handler]
pub async fn me(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<MeResponse>, StatusCode> {
    let user = sqlx::query_as::<_, MeUser>(
        "SELECT id, email, display_name, role, status, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at FROM users WHERE id = ? LIMIT 1",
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
        created_at: user.created_at,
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

    let result = sqlx::query(
        "UPDATE users SET display_name = ?, updated_at = CURRENT_TIMESTAMP(3) WHERE id = ?",
    )
    .bind(&display_name)
    .bind(auth_user.user_id as i64)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    // Log audit
    let _ = audit::log_audit(
        &state.db,
        Some(auth_user.user_id),
        "update_profile",
        "user",
        auth_user.user_id,
        None,
        None,
    )
    .await;

    // Trả về thông tin mới
    let user = sqlx::query_as::<_, MeUser>(
        "SELECT id, email, display_name, role, status, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at FROM users WHERE id = ? LIMIT 1",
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
        created_at: user.created_at,
    }))
}

/// Đổi mật khẩu
#[axum::debug_handler]
pub async fn change_password(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(input): Json<ChangePasswordRequest>,
) -> Result<Response, StatusCode> {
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
    let password_hash =
        PasswordHash::new(&user.password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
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
    sqlx::query(
        "UPDATE users SET password_hash = ?, updated_at = CURRENT_TIMESTAMP(3) WHERE id = ?",
    )
    .bind(new_password_hash)
    .bind(auth_user.user_id as i64)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Revoke all refresh tokens (force re-login on other devices)
    let _ = token::revoke_all_refresh_tokens(&state.db, auth_user.user_id).await;

    // Log audit
    let _ = audit::log_audit(
        &state.db,
        Some(auth_user.user_id),
        "change_password",
        "user",
        auth_user.user_id,
        None,
        None,
    )
    .await;

    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, cleared_refresh_cookie());
    Ok(response)
}

/// Đăng xuất khỏi tất cả thiết bị (revoke all refresh tokens)
#[axum::debug_handler]
pub async fn logout_all(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Response, StatusCode> {
    let _ = token::revoke_all_refresh_tokens(&state.db, auth_user.user_id).await;

    // Log audit
    let _ = audit::log_audit(
        &state.db,
        Some(auth_user.user_id),
        "logout_all",
        "user",
        auth_user.user_id,
        None,
        None,
    )
    .await;

    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, cleared_refresh_cookie());
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::{
        REFRESH_COOKIE, cleared_refresh_cookie, refresh_cookie, refresh_token_from_cookie,
    };
    use axum::http::{HeaderMap, HeaderValue, header};

    #[test]
    fn refresh_cookie_is_http_only_secure_and_same_site() {
        let cookie = refresh_cookie("token-value", 60).unwrap();
        let cookie = cookie.to_str().unwrap();
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("SameSite=Strict"));
        assert!(cookie.contains("Max-Age=60"));
    }

    #[test]
    fn refresh_cookie_parser_selects_exact_cookie_name() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("other=1; algohub_refresh=abc123; suffix_algohub_refresh=x"),
        );
        assert_eq!(
            refresh_token_from_cookie(&headers).as_deref(),
            Some("abc123")
        );
        assert!(REFRESH_COOKIE == "algohub_refresh");
    }

    #[test]
    fn clearing_cookie_uses_same_path_and_http_only_flags() {
        let cookie = cleared_refresh_cookie().to_str().unwrap().to_owned();
        assert!(cookie.contains("Path=/api/v1/auth"));
        assert!(cookie.contains("Max-Age=0"));
        assert!(cookie.contains("HttpOnly"));
    }
}
