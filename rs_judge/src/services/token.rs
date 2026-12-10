use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use sqlx::{MySqlPool, Row};

use crate::models::auth::Claims;

const ACCESS_TOKEN_LIFETIME_SECONDS: u64 = 3600; // 1 giờ
const REFRESH_TOKEN_LIFETIME_SECONDS: u64 = 60 * 60 * 24 * 30; // 30 ngày

/// Tạo access token (ngắn hạn, 1h)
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
        exp: now + ACCESS_TOKEN_LIFETIME_SECONDS as usize,
    };
    let key = EncodingKey::from_secret(secret.as_bytes())?;
    encode(&Header::new(Algorithm::HS256), &claims, &key)
}

/// Verify access token, trả về Claims nếu hợp lệ
pub fn verify_access_token(token: &str, secret: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let key = DecodingKey::from_secret(secret.as_bytes());
    let validation = Validation::new(Algorithm::HS256);
    let token_data = decode::<Claims>(token, &key?, &validation)?;
    Ok(token_data.claims)
}

/// Tạo refresh token ngẫu nhiên (32 byte), lưu hash vào DB
/// Trả về (plaintext_token, token_hash, family_id, expires_at)
pub async fn create_refresh_token(
    db: &MySqlPool,
    user_id: u64,
) -> Result<(String, [u8; 32], [u8; 16], chrono::DateTime<chrono::Utc>), sqlx::Error> {
    use rand::RngCore;

    // Tạo token ngẫu nhiên 32 byte
    let mut plaintext_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut plaintext_bytes);
    let plaintext_token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&plaintext_bytes);

    // Hash token (SHA-256) để lưu DB
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(&plaintext_bytes);
    let token_hash: [u8; 32] = hasher.finalize().into();

    // Family ID để detect token reuse (rotation)
    let mut family_bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut family_bytes);

    let expires_at = chrono::Utc::now() + chrono::Duration::seconds(REFRESH_TOKEN_LIFETIME_SECONDS as i64);
    let expires_at_naive = expires_at.naive_utc(); // MySQL DATETIME không có timezone

    sqlx::query(
        r#"
        INSERT INTO refresh_tokens (user_id, token_hash, family_id, expires_at)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(user_id as i64)
    .bind(token_hash)
    .bind(family_bytes)
    .bind(expires_at_naive)
    .execute(db)
    .await?;

    Ok((plaintext_token, token_hash, family_bytes, expires_at))
}

/// Verify refresh token: kiểm tra hash, chưa revoked, chưa hết hạn
/// Trả về (user_id, family_id) nếu hợp lệ
pub async fn verify_refresh_token(
    db: &MySqlPool,
    plaintext_token: &str,
) -> Result<(u64, [u8; 16]), sqlx::Error> {
    use sha2::{Digest, Sha256};

    // Hash token để so sánh
    let mut hasher = Sha256::new();
    hasher.update(plaintext_token.as_bytes());
    let token_hash: [u8; 32] = hasher.finalize().into();

    let row = sqlx::query(
        r#"
        SELECT id, user_id, family_id, expires_at, revoked_at
        FROM refresh_tokens
        WHERE token_hash = ?
        LIMIT 1
        "#,
    )
    .bind(token_hash)
    .fetch_optional(db)
    .await?;

    let row = match row {
        Some(r) => r,
        None => return Err(sqlx::Error::RowNotFound),
    };

    let revoked_at: Option<chrono::NaiveDateTime> = row.try_get("revoked_at")?;
    if revoked_at.is_some() {
        return Err(sqlx::Error::RowNotFound); // Token đã bị thu hồi
    }

    let expires_at: chrono::NaiveDateTime = row.try_get("expires_at")?;
    let expires_at_utc: chrono::DateTime<chrono::Utc> = chrono::DateTime::from_naive_utc_and_offset(expires_at, chrono::Utc);
    if expires_at_utc < chrono::Utc::now() {
        return Err(sqlx::Error::RowNotFound); // Token hết hạn
    }

    let user_id: i64 = row.try_get("user_id")?;
    let family_id: [u8; 16] = row.try_get("family_id")?;

    Ok((user_id as u64, family_id))
}

/// Rotate refresh token: revoke token cũ, tạo token mới cùng family
/// Trả về (plaintext_token_mới, expires_at_mới)
pub async fn rotate_refresh_token(
    db: &MySqlPool,
    user_id: u64,
    old_family_id: [u8; 16],
) -> Result<(String, chrono::DateTime<chrono::Utc>), sqlx::Error> {
    use rand::RngCore;
    use sha2::{Digest, Sha256};

    // Tạo token mới
    let mut plaintext_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut plaintext_bytes);
    let plaintext_token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&plaintext_bytes);

    let mut hasher = Sha256::new();
    hasher.update(&plaintext_bytes);
    let new_token_hash: [u8; 32] = hasher.finalize().into();

    let expires_at = chrono::Utc::now() + chrono::Duration::seconds(REFRESH_TOKEN_LIFETIME_SECONDS as i64);
    let expires_at_naive = expires_at.naive_utc();

    // Tạo record mới
    let new_id = sqlx::query(
        r#"
        INSERT INTO refresh_tokens (user_id, token_hash, family_id, expires_at)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(user_id as i64)
    .bind(new_token_hash)
    .bind(old_family_id)
    .bind(expires_at_naive)
    .execute(db)
    .await?
    .last_insert_id();

    // Revoke token cũ (đánh dấu replaced_by = new_id)
    let now_naive = chrono::Utc::now().naive_utc();
    sqlx::query(
        r#"
        UPDATE refresh_tokens
        SET revoked_at = ?, replaced_by = ?
        WHERE family_id = ? AND user_id = ? AND revoked_at IS NULL
        "#,
    )
    .bind(now_naive)
    .bind(new_id as i64)
    .bind(old_family_id)
    .bind(user_id as i64)
    .execute(db)
    .await?;

    Ok((plaintext_token, expires_at))
}

/// Revoke tất cả refresh token của user (logout all devices)
#[allow(dead_code)]
pub async fn revoke_all_refresh_tokens(db: &MySqlPool, user_id: u64) -> Result<u64, sqlx::Error> {
    let now_naive = chrono::Utc::now().naive_utc();
    let result = sqlx::query(
        r#"
        UPDATE refresh_tokens
        SET revoked_at = ?
        WHERE user_id = ? AND revoked_at IS NULL
        "#,
    )
    .bind(now_naive)
    .bind(user_id as i64)
    .execute(db)
    .await?;

    Ok(result.rows_affected())
}

/// Revoke một refresh token cụ thể (logout single device)
pub async fn revoke_refresh_token(db: &MySqlPool, token_hash: [u8; 32]) -> Result<bool, sqlx::Error> {
    let now_naive = chrono::Utc::now().naive_utc();
    let result = sqlx::query(
        r#"
        UPDATE refresh_tokens
        SET revoked_at = ?
        WHERE token_hash = ? AND revoked_at IS NULL
        "#,
    )
    .bind(now_naive)
    .bind(token_hash)
    .execute(db)
    .await?;

    Ok(result.rows_affected() > 0)
}
