use sqlx::MySqlPool;

#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub jwt_secret: String,
}

pub struct AppEnv {
    pub database_url: String,
    pub jwt_secret: String,
    pub web_address: String,
}

impl AppEnv {
    pub fn new() -> Self {
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL chưa được thiết lập. Hãy kiểm tra file .env");

        let jwt_secret = std::env::var("JWT_SECRET")
            .expect("JWT_SECRET chưa được thiết lập. Hãy kiểm tra file .env");
        if jwt_secret.len() < 32 {
            panic!("JWT_SECRET cần có tối thiểu 32 byte");
        }

        let web_address = std::env::var("LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
        Self {
            database_url,
            jwt_secret,
            web_address,
        }
    }
}
