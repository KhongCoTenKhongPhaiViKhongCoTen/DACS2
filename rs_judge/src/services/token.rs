use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};

use crate::models::auth::Claims;

const TOKEN_LIFETIME_SECONDS: u64 = 3600;

pub fn create_access_token(
    user_id: u64,
    role: &str,
    secret: &str,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as usize;
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_owned(),
        iat: now,
        exp: now + TOKEN_LIFETIME_SECONDS as usize,
    };
    let key = EncodingKey::from_secret(secret.as_bytes())?;
    encode(&Header::new(Algorithm::HS256), &claims, &key)
}
