mod handlers;
mod models;
mod services;
mod state;

use axum::{
    Router,
    routing::{get, post},
};
use sqlx::mysql::MySqlPoolOptions;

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
    Router::new()
        .route("/", get(handlers::web::index))
        .route("/login", get(handlers::web::login))
        .route("/register", get(handlers::web::register))
        .route("/assets/auth.css", get(handlers::web::stylesheet))
        .route("/assets/login.js", get(handlers::web::login_script))
        .route("/assets/register.js", get(handlers::web::register_script))
        .route("/assets/home.js", get(handlers::web::home_script))
        .route("/health", get(handlers::health::health))
        .route("/api/v1/auth/register", post(handlers::auth::register))
        .route("/api/v1/auth/login", post(handlers::auth::login))
        .with_state(state)
}
