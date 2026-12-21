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
    response::Response,
    routing::{delete, get, patch, post, put},
};
use sqlx::{Row, mysql::MySqlPoolOptions};

#[tokio::main]
async fn main() {
    let app_env = state::AppEnv::new();

    let db = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&app_env.database_url)
        .await
        .expect("Không kết nối được MySQL. Hãy kiểm tra MySQL và DATABASE_URL");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Không chạy được migration database");

    let app_state = state::AppState {
        db,
        jwt_secret: app_env.jwt_secret,
    };
    let app = build_router(app_state.clone());
    let worker_state = app_state;
    tokio::spawn(async move {
        services::worker::run(worker_state).await;
    });
    let addr: &str = &app_env.web_address;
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
        .route("/admin/users", get(handlers::web::user_admin))
        .route("/problems", get(handlers::web::problems))
        .route("/problems/{slug}", get(handlers::web::index))
        .route("/admin/problems", get(handlers::web::problem_admin))
        .route("/admin/problems/new", get(handlers::web::problem_admin))
        .route(
            "/admin/problems/{id}/edit",
            get(handlers::web::problem_admin),
        )
        .route("/assets/auth.css", get(handlers::web::stylesheet))
        .route("/assets/login.js", get(handlers::web::login_script))
        .route("/assets/register.js", get(handlers::web::register_script))
        .route("/assets/home.js", get(handlers::web::home_script))
        .route("/assets/account.js", get(handlers::web::account_script))
        .route(
            "/assets/user-admin.js",
            get(handlers::web::user_admin_script),
        )
        .route(
            "/assets/user-admin.css",
            get(handlers::web::user_admin_stylesheet),
        )
        .route(
            "/assets/problem-admin.js",
            get(handlers::web::problem_admin_script),
        )
        .route(
            "/assets/problem-admin.css",
            get(handlers::web::problem_admin_stylesheet),
        )
        .route("/health", get(handlers::health::health))
        .route("/api/v1/problems", get(handlers::problems::list))
        .route("/api/v1/problems/{slug}", get(handlers::problems::detail))
        .route("/api/v1/auth/register", post(handlers::auth::register))
        .route("/api/v1/auth/login", post(handlers::auth::login))
        .route("/api/v1/auth/refresh", post(handlers::auth::refresh))
        .route("/api/v1/auth/logout", post(handlers::auth::logout));

    // Protected routes (cần access token)
    let protected_routes = Router::new()
        .route(
            "/api/v1/auth/me",
            get(handlers::auth::me).patch(handlers::auth::update_profile),
        )
        .route(
            "/api/v1/auth/password",
            patch(handlers::auth::change_password),
        )
        .route("/api/v1/auth/logout-all", post(handlers::auth::logout_all))
        .route(
            "/api/v1/problems/{slug}/code",
            get(handlers::code::get).put(handlers::code::save),
        )
        .route("/api/v1/problems/{slug}/run", post(handlers::code::run))
        .route(
            "/api/v1/problems/{slug}/submit",
            post(handlers::code::submit),
        )
        .route(
            "/api/v1/problems/{slug}/submissions",
            get(handlers::code::list_submissions),
        )
        .route(
            "/api/v1/submissions/{id}",
            get(handlers::code::get_submission),
        )
        .route(
            "/api/v1/admin/problems",
            get(handlers::problem_admin::list).post(handlers::problem_admin::create),
        )
        .route(
            "/api/v1/admin/users",
            get(handlers::user_admin::list),
        )
        .route(
            "/api/v1/admin/users/{user_id}",
            patch(handlers::user_admin::update),
        )
        .route(
            "/api/v1/admin/problems/{id}",
            get(handlers::problem_admin::get)
                .put(handlers::problem_admin::update)
                .delete(handlers::problem_admin::delete),
        )
        .route(
            "/api/v1/admin/problems/{id}/publish",
            post(handlers::problem_admin::publish),
        )
        .route(
            "/api/v1/admin/problems/{id}/archive",
            post(handlers::problem_admin::archive),
        )
        .route(
            "/api/v1/admin/problems/{id}/workspace",
            get(handlers::problem_admin::workspace_get),
        )
        .route(
            "/api/v1/admin/problems/{id}/workspace/{file}",
            put(handlers::problem_admin::workspace_save),
        )
        .route(
            "/api/v1/admin/problems/{id}/workspace/run",
            post(handlers::problem_admin::workspace_run),
        )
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
) -> Result<Response, (StatusCode, &'static str)> {
    use crate::services::token::verify_access_token;

    let auth_header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Thiếu Authorization header"))?;

    let token = auth_header.strip_prefix("Bearer ").ok_or((
        StatusCode::UNAUTHORIZED,
        "Authorization header phải có dạng 'Bearer <token>'",
    ))?;

    let claims = verify_access_token(token, &state.jwt_secret).map_err(|e| {
        tracing::warn!("Invalid access token in middleware: {}", e);
        (
            StatusCode::UNAUTHORIZED,
            "Token không hợp lệ hoặc đã hết hạn",
        )
    })?;

    let user_id = claims
        .sub
        .parse::<u64>()
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Token không hợp lệ"))?;

    // Đọc vai trò hiện tại từ database để thay đổi quyền có hiệu lực ngay.
    let user = sqlx::query("SELECT role, status FROM users WHERE id = ? LIMIT 1")
        .bind(user_id as i64)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi database"))?;

    let Some(user) = user else {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Tài khoản không tồn tại hoặc đã bị khóa",
        ));
    };
    let status = user
        .try_get::<String, _>("status")
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi database"))?;
    if status != "active" {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Tài khoản không tồn tại hoặc đã bị khóa",
        ));
    }
    let role = user
        .try_get::<String, _>("role")
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi database"))?;

    // Thêm user info vào request extensions để handler dùng
    req.extensions_mut()
        .insert(crate::services::auth::AuthUser {
            user_id,
            role,
        });

    Ok(next.run(req).await)
}
