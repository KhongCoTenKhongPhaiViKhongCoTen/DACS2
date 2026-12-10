use axum::{
    http::header,
    response::{Html, IntoResponse},
};

pub async fn index() -> Html<&'static str> {
    Html(include_str!("../../static/index.html"))
}

pub async fn login() -> Html<&'static str> {
    Html(include_str!("../../static/login.html"))
}

pub async fn register() -> Html<&'static str> {
    Html(include_str!("../../static/register.html"))
}

pub async fn account() -> Html<&'static str> {
    Html(include_str!("../../static/account.html"))
}

pub async fn stylesheet() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../static/css/auth.css"),
    )
}

pub async fn login_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../static/js/login.js"),
    )
}

pub async fn register_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../static/js/register.js"),
    )
}

pub async fn home_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../static/js/home.js"),
    )
}

pub async fn account_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../static/js/account.js"),
    )
}
