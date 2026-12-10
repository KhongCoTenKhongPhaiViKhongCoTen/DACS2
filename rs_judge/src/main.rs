mod handlers;
mod models;
mod services;
mod state;

use axum::{
    Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::{get, patch, post},
};
use sqlx::{mysql::MySqlPoolOptions, Row};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL").expect("Thiếu DATABASE_URL. Hãy kiểm tra file .env");
    let jwt_secret = std::env::var("JWT_SECRET").expect("Thiếu JWT_SECRET. Hãy kiểm tra file .env");
    if jwt_secret.len() < 32 {
        panic!("JWT_SECRET cần có tối thiểu 32 byte");
    }
    let db = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Không kết nối được MySQL. Hãy kiểm tra MySQL và DATABASE_URL");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Không chạy được migration database");

    let app = build_router(state::AppState { db, jwt_secret });
    let addr = std::env::var("LISTEN_ADDR").unwrap_or("127.0.0.1:3000".to_owned());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|error| panic!("Không thể mở địa chỉ {addr}: {error}"));

    println!("Server đang chạy tại http://{addr}");
    axum::serve(listener, app).await.expect("Server gặp lỗi");
}

fn build_router(state: state::AppState) -> Router {
    // Public routes
    let public_routes = Router::new()
        .route("/", get(handlers::web::index))
        .route("/login", get(handlers::web::login))
        .route("/register", get(handlers::web::register))
        .route("/account", get(handlers::web::account))
        .route("/assets/auth.css", get(handlers::web::stylesheet))
        .route("/assets/login.js", get(handlers::web::login_script))
        .route("/assets/register.js", get(handlers::web::register_script))
        .route("/assets/home.js", get(handlers::web::home_script))
        .route("/assets/account.js", get(handlers::web::account_script))
        .route("/health", get(handlers::health::health))
        .route("/api/v1/auth/register", post(handlers::auth::register))
        .route("/api/v1/auth/login", post(handlers::auth::login))
        .route("/api/v1/auth/refresh", post(handlers::auth::refresh))
        .route("/api/v1/auth/logout", post(handlers::auth::logout));

    // Protected routes (cần access token)
    let protected_routes = Router::new()
        .route("/api/v1/auth/me", get(handlers::auth::me))
        .route("/api/v1/auth/me", patch(handlers::auth::update_profile))
        .route("/api/v1/auth/password", patch(handlers::auth::change_password))
        .route("/api/v1/auth/logout-all", post(handlers::auth::logout_all))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(state)
}

/// Middleware xác thực JWT cho protected routes
async fn auth_middleware(
    State(state): State<state::AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, Response> {
    use crate::services::token::verify_access_token;

    let auth_header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                "Thiếu Authorization header",
            )
                .into_response()
        })?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                "Authorization header phải có dạng 'Bearer <token>'",
            )
                .into_response()
        })?;

    let claims = verify_access_token(token, &state.jwt_secret).map_err(|e| {
        tracing::warn!("Invalid access token in middleware: {}", e);
        (
            StatusCode::UNAUTHORIZED,
            "Token không hợp lệ hoặc đã hết hạn",
        )
            .into_response()
    })?;

    let user_id = claims.sub.parse::<u64>().map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            "Token không hợp lệ",
        )
            .into_response()
    })?;

    // Kiểm tra user còn active
    let _user = sqlx::query("SELECT status FROM users WHERE id = ? LIMIT 1")
        .bind(user_id as i64)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Lỗi database",
            )
                .into_response()
        })?
        .filter(|u| {
            let status: String = u.try_get("status").unwrap_or_default();
            status == "active"
        })
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                "Tài khoản không tồn tại hoặc đã bị khóa",
            )
                .into_response()
        })?;

    // Thêm user info vào request extensions để handler dùng
    req.extensions_mut().insert(crate::services::auth::AuthUser {
        user_id,
        role: claims.role,
    });

    Ok(next.run(req).await)
}
