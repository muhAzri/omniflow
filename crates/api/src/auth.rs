use dioxus::fullstack::{SetCookie, SetHeader};
use dioxus::prelude::*;
use omniflow_contracts::{LoginRequest, RegisterRequest, UserDto};

#[cfg(feature = "server")]
use {
    crate::server::{self, AppState},
    dioxus::server::axum::Extension,
};

#[post("/api/auth/register", state: Extension<AppState>)]
pub async fn register(request: RegisterRequest) -> Result<SetHeader<SetCookie>, ServerFnError> {
    let signed_in = state
        .identity
        .register(&request.name, &request.email, &request.password)
        .await
        .map_err(server::identity_error)?;
    server::cookie(&state, Some(&signed_in.token))
}

#[post("/api/auth/login", state: Extension<AppState>)]
pub async fn login(request: LoginRequest) -> Result<SetHeader<SetCookie>, ServerFnError> {
    let signed_in = state
        .identity
        .login(&request.email, &request.password)
        .await
        .map_err(server::identity_error)?;
    server::cookie(&state, Some(&signed_in.token))
}

#[post("/api/auth/logout", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn logout() -> Result<SetHeader<SetCookie>, ServerFnError> {
    if let Some(token) = server::session_token(&headers) {
        state
            .identity
            .logout(&token)
            .await
            .map_err(server::identity_error)?;
    }
    server::cookie(&state, None)
}

#[get("/api/auth/me", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn me() -> Result<UserDto, ServerFnError> {
    let profile = server::current_user(&state, &headers).await?;
    Ok(UserDto {
        name: profile.name,
        email: profile.email,
    })
}
