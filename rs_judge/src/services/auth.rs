use axum::http::StatusCode;

/// Kết quả xác thực: user_id, role
/// Được insert vào request extensions bởi auth_middleware
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: u64,
    pub role: String,
}

/// Kiểm tra role: chỉ cho phép các role trong danh sách
#[allow(dead_code)]
pub fn require_roles(
    allowed: &'static [&'static str],
) -> impl Fn(&AuthUser) -> Result<(), StatusCode> {
    move |user: &AuthUser| {
        if allowed.iter().any(|r| *r == user.role) {
            Ok(())
        } else {
            Err(StatusCode::FORBIDDEN)
        }
    }
}

/// Helper: chỉ admin
#[allow(dead_code)]
pub fn require_admin(user: &AuthUser) -> Result<(), StatusCode> {
    require_roles(&["admin"])(user)
}

/// Helper: admin hoặc editor
#[allow(dead_code)]
pub fn require_editor_or_admin(user: &AuthUser) -> Result<(), StatusCode> {
    require_roles(&["admin", "editor"])(user)
}

/// Helper: bất kỳ user đã đăng nhập (learner, editor, admin)
#[allow(dead_code)]
pub fn require_auth(user: &AuthUser) -> Result<(), StatusCode> {
    require_roles(&["learner", "editor", "admin"])(user)
}
