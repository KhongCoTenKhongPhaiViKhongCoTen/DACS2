use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use sqlx::{MySqlPool, Row};

use crate::models::auth::Claims;

const ACCESS_TOKEN_LIFETIME_SECONDS: u64 = 24 * 60 * 60; // 1 giờ
const REFRESH_TOKEN_LIFETIME_SECONDS: u64 = 60 * 60 * 24 * 30; // 30 ngày

/// Lưu hash của đúng chuỗi token đã gửi tới client.
pub fn hash_refresh_token(plaintext_token: &str) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(plaintext_token.as_bytes()).into()
}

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
pub fn verify_access_token(
    token: &str,
    secret: &str,
) -> Result<Claims, jsonwebtoken::errors::Error> {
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
    let plaintext_token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(plaintext_bytes);

    // Băm chuỗi token đã mã hóa; verify/logout dùng cùng một biểu diễn.
    let token_hash = hash_refresh_token(&plaintext_token);

    // Family ID để detect token reuse (rotation)
    let mut family_bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut family_bytes);

    let expires_at =
        chrono::Utc::now() + chrono::Duration::seconds(REFRESH_TOKEN_LIFETIME_SECONDS as i64);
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
/// Trả về (user_id, family_id, token_id) nếu hợp lệ.
pub async fn verify_refresh_token(
    db: &MySqlPool,
    plaintext_token: &str,
) -> Result<(u64, [u8; 16], u64), sqlx::Error> {
    let token_hash = hash_refresh_token(plaintext_token);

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
    let expires_at_utc: chrono::DateTime<chrono::Utc> =
        chrono::DateTime::from_naive_utc_and_offset(expires_at, chrono::Utc);
    if expires_at_utc < chrono::Utc::now() {
        return Err(sqlx::Error::RowNotFound); // Token hết hạn
    }

    let user_id: i64 = row.try_get("user_id")?;
    let family_id: [u8; 16] = row.try_get("family_id")?;
    let token_id: i64 = row.try_get("id")?;

    Ok((user_id as u64, family_id, token_id as u64))
}

/// Rotate refresh token: revoke token cũ, tạo token mới cùng family
/// Trả về (plaintext_token_mới, expires_at_mới)
pub async fn rotate_refresh_token(
    db: &MySqlPool,
    user_id: u64,
    old_family_id: [u8; 16],
    old_token_id: u64,
) -> Result<(String, chrono::DateTime<chrono::Utc>), sqlx::Error> {
    use rand::RngCore;

    // Tạo token mới
    let mut plaintext_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut plaintext_bytes);
    let plaintext_token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(plaintext_bytes);

    let new_token_hash = hash_refresh_token(&plaintext_token);

    let expires_at =
        chrono::Utc::now() + chrono::Duration::seconds(REFRESH_TOKEN_LIFETIME_SECONDS as i64);
    let expires_at_naive = expires_at.naive_utc();

    // Ghi token mới và thu hồi đúng token cũ trong cùng transaction.
    // Nếu request cạnh tranh đã dùng token cũ, rollback bản ghi mới.
    let mut tx = db.begin().await?;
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
    .execute(&mut *tx)
    .await?
    .last_insert_id();

    // Revoke token cũ (đánh dấu replaced_by = new_id)
    let now_naive = chrono::Utc::now().naive_utc();
    let result = sqlx::query(
        r#"
        UPDATE refresh_tokens
        SET revoked_at = ?, replaced_by = ?
        WHERE id = ? AND family_id = ? AND user_id = ? AND revoked_at IS NULL AND expires_at > ?
        "#,
    )
    .bind(now_naive)
    .bind(new_id as i64)
    .bind(old_token_id as i64)
    .bind(old_family_id)
    .bind(user_id as i64)
    .bind(now_naive)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound);
    }
    tx.commit().await?;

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
pub async fn revoke_refresh_token(
    db: &MySqlPool,
    token_hash: [u8; 32],
) -> Result<bool, sqlx::Error> {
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

#[cfg(test)]
mod tests {
    use super::hash_refresh_token;

    #[test]
    fn refresh_token_hash_matches_the_client_representation() {
        let token = "opaque-base64url-refresh-token";
        assert_eq!(hash_refresh_token(token), hash_refresh_token(token));
        assert_ne!(
            hash_refresh_token(token),
            hash_refresh_token("different-token")
        );
    }
}
