use serde_json;
use sqlx::{MySqlPool, QueryBuilder};

/// Ghi audit log cho các hành động nhạy cảm
/// - actor_user_id: None nếu hành động không cần xác thực (ví dụ: đăng ký thất bại)
/// - action: tên hành động (login, logout, register, password_change, role_change, problem_publish, ...)
/// - entity_type: loại entity (user, problem, submission, test_case, ...)
/// - entity_id: ID của entity
/// - request_id: correlation ID cho tracing
/// - metadata: JSON thêm (không chứa PII, mật khẩu, token, source code, test ẩn)
pub async fn log_audit(
    db: &MySqlPool,
    actor_user_id: Option<u64>,
    action: &str,
    entity_type: &str,
    entity_id: u64,
    request_id: Option<&str>,
    metadata: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    let metadata_str = metadata.map(|v| v.to_string());

    let mut query_builder = QueryBuilder::new(
        "INSERT INTO audit_logs (actor_user_id, action, entity_type, entity_id, request_id, metadata) VALUES (",
    );
    query_builder.push_bind(actor_user_id.map(|id| id as i64));
    query_builder.push(", ");
    query_builder.push_bind(action);
    query_builder.push(", ");
    query_builder.push_bind(entity_type);
    query_builder.push(", ");
    query_builder.push_bind(entity_id as i64);
    query_builder.push(", ");
    query_builder.push_bind(request_id);
    query_builder.push(", ");
    query_builder.push_bind(metadata_str);
    query_builder.push(")");

    query_builder.build().execute(db).await?;

    Ok(())
}

/// Helper: log đăng nhập thành công
pub async fn log_login(
    db: &MySqlPool,
    user_id: u64,
    request_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    log_audit(
        db,
        Some(user_id),
        "login",
        "user",
        user_id,
        request_id,
        None,
    )
    .await
}

/// Helper: log đăng ký
pub async fn log_register(
    db: &MySqlPool,
    user_id: u64,
    request_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    log_audit(
        db,
        Some(user_id),
        "register",
        "user",
        user_id,
        request_id,
        None,
    )
    .await
}

/// Helper: log đăng ký thất bại (trùng email, validation error)
pub async fn log_register_failed(
    db: &MySqlPool,
    email: &str,
    reason: &str,
    request_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    let metadata = serde_json::json!({ "email": email, "reason": reason });
    log_audit(
        db,
        None,
        "register_failed",
        "user",
        0,
        request_id,
        Some(metadata),
    )
    .await
}

/// Helper: log refresh token
pub async fn log_refresh(
    db: &MySqlPool,
    user_id: u64,
    request_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    log_audit(
        db,
        Some(user_id),
        "token_refresh",
        "user",
        user_id,
        request_id,
        None,
    )
    .await
}
