use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{Json, extract::State, http::StatusCode};

use crate::{
    models::auth::{LoginRequest, LoginResponse, LoginUser, RegisterRequest, RegisterResponse},
    services::token,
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
    if input.password.chars().count() < 8 || input.password.len() > 128 {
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
            return Err(StatusCode::CONFLICT);
        }
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse {
            id: result.last_insert_id(),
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

    Ok(Json(LoginResponse {
        access_token,
        token_type: "Bearer",
        expires_in: 3600,
        user: RegisterResponse {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            role: user.role,
        },
    }))
}
