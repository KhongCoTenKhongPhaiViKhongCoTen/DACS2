use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};

async fn static_content(path: &str, bundled: &'static str) -> Result<String, StatusCode> {
    if cfg!(debug_assertions) {
        let file_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("static")
            .join(path);
        tokio::fs::read_to_string(&file_path)
            .await
            .map_err(|error| {
                tracing::error!(path, %error, "Failed to read frontend file");
                StatusCode::INTERNAL_SERVER_ERROR
            })
    } else {
        Ok(bundled.to_owned())
    }
}

async fn html_page(path: &str, bundled: &'static str) -> Result<Response, StatusCode> {
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        axum::response::Html(static_content(path, bundled).await?),
    )
        .into_response())
}

async fn asset(
    path: &str,
    bundled: &'static str,
    content_type: &'static str,
) -> Result<Response, StatusCode> {
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store"),
        ],
        static_content(path, bundled).await?,
    )
        .into_response())
}

pub async fn index() -> Result<Response, StatusCode> {
    html_page("index.html", include_str!("../../static/index.html")).await
}

pub async fn login() -> Result<Response, StatusCode> {
    html_page("login.html", include_str!("../../static/login.html")).await
}

pub async fn register() -> Result<Response, StatusCode> {
    html_page("register.html", include_str!("../../static/register.html")).await
}

pub async fn account() -> Result<Response, StatusCode> {
    html_page("account.html", include_str!("../../static/account.html")).await
}

pub async fn user_admin() -> Result<Response, StatusCode> {
    html_page(
        "user-admin.html",
        include_str!("../../static/user-admin.html"),
    )
    .await
}

pub async fn problems() -> Redirect {
    Redirect::to("/")
}

pub async fn problem_admin() -> Result<Response, StatusCode> {
    html_page(
        "problem-admin.html",
        include_str!("../../static/problem-admin.html"),
    )
    .await
}

pub async fn stylesheet() -> Result<Response, StatusCode> {
    asset(
        "css/auth.css",
        include_str!("../../static/css/auth.css"),
        "text/css; charset=utf-8",
    )
    .await
}

pub async fn login_script() -> Result<Response, StatusCode> {
    asset(
        "js/login.js",
        include_str!("../../static/js/login.js"),
        "text/javascript; charset=utf-8",
    )
    .await
}

pub async fn register_script() -> Result<Response, StatusCode> {
    asset(
        "js/register.js",
        include_str!("../../static/js/register.js"),
        "text/javascript; charset=utf-8",
    )
    .await
}

pub async fn home_script() -> Result<Response, StatusCode> {
    asset(
        "js/home.js",
        include_str!("../../static/js/home.js"),
        "text/javascript; charset=utf-8",
    )
    .await
}

pub async fn account_script() -> Result<Response, StatusCode> {
    asset(
        "js/account.js",
        include_str!("../../static/js/account.js"),
        "text/javascript; charset=utf-8",
    )
    .await
}

pub async fn user_admin_script() -> Result<Response, StatusCode> {
    asset(
        "js/user-admin.js",
        include_str!("../../static/js/user-admin.js"),
        "text/javascript; charset=utf-8",
    )
    .await
}

pub async fn user_admin_stylesheet() -> Result<Response, StatusCode> {
    asset(
        "css/user-admin.css",
        include_str!("../../static/css/user-admin.css"),
        "text/css; charset=utf-8",
    )
    .await
}

pub async fn problem_admin_script() -> Result<Response, StatusCode> {
    asset(
        "js/problem-admin.js",
        include_str!("../../static/js/problem-admin.js"),
        "text/javascript; charset=utf-8",
    )
    .await
}

pub async fn problem_admin_stylesheet() -> Result<Response, StatusCode> {
    asset(
        "css/problem-admin.css",
        include_str!("../../static/css/problem-admin.css"),
        "text/css; charset=utf-8",
    )
    .await
}
