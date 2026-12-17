//! Server-only glue: state, session cookie and error mapping.

use std::sync::Arc;

use dioxus::fullstack::{HeaderMap, SetCookie, SetHeader};
use dioxus::prelude::ServerFnError;
use identity_application::{IdentityError, IdentityService, Profile, SESSION_TTL_SECONDS};
use omniflow_contracts::{FlowDto, FlowStatusDto, StepDto};
use workflow_application::{WorkflowError, WorkflowService};
use workflow_domain::{Flow, FlowStatus};

const COOKIE: &str = "omniflow_session";

#[derive(Clone, Copy)]
pub struct HttpSettings {
    /// Send the session cookie over HTTPS only.
    pub secure_cookie: bool,
}

#[derive(Clone)]
pub struct AppState {
    pub identity: Arc<IdentityService>,
    pub workflow: Arc<WorkflowService>,
    pub http: HttpSettings,
}

pub(crate) fn error(code: u16, message: impl Into<String>) -> ServerFnError {
    ServerFnError::ServerError {
        message: message.into(),
        code,
        details: None,
    }
}

fn internal(cause: impl std::fmt::Display) -> ServerFnError {
    // Details go to the log, never to the client.
    tracing::error!("request failed: {cause}");
    error(500, "Terjadi kesalahan di server")
}

pub(crate) fn identity_error(e: IdentityError) -> ServerFnError {
    let code = match &e {
        IdentityError::Rule(_) => 422,
        IdentityError::EmailTaken => 409,
        IdentityError::InvalidCredentials | IdentityError::Unauthenticated => 401,
        IdentityError::Port(_) => return internal(e),
    };
    error(code, e.to_string())
}

pub(crate) fn workflow_error(e: WorkflowError) -> ServerFnError {
    let code = match &e {
        WorkflowError::Rule(_) => 422,
        WorkflowError::NotFound => 404,
        WorkflowError::Stale => 409,
        WorkflowError::Unavailable(_) => return internal(e),
    };
    error(code, e.to_string())
}

pub(crate) fn session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all("cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, value)| *name == COOKIE && !value.is_empty())
        .map(|(_, value)| value.to_owned())
}

pub(crate) async fn current_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Profile, ServerFnError> {
    let token =
        session_token(headers).ok_or_else(|| identity_error(IdentityError::Unauthenticated))?;
    state
        .identity
        .authenticate(&token)
        .await
        .map_err(identity_error)
}

/// `token = None` clears the cookie.
pub(crate) fn cookie(
    state: &AppState,
    token: Option<&str>,
) -> Result<SetHeader<SetCookie>, ServerFnError> {
    let (value, max_age) = match token {
        Some(token) => (token, SESSION_TTL_SECONDS),
        None => ("", 0),
    };
    let secure = if state.http.secure_cookie {
        "; Secure"
    } else {
        ""
    };
    SetHeader::new(format!(
        "{COOKIE}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    ))
    .map_err(internal)
}

pub(crate) fn flow_dto(flow: &Flow) -> FlowDto {
    FlowDto {
        id: flow.id().0.to_string(),
        name: flow.name().to_owned(),
        status: match flow.status() {
            FlowStatus::Draft => FlowStatusDto::Draft,
            FlowStatus::Active => FlowStatusDto::Active,
            FlowStatus::Completed => FlowStatusDto::Completed,
        },
        steps: flow
            .steps()
            .iter()
            .map(|s| StepDto {
                title: s.title.clone(),
                done: s.done,
            })
            .collect(),
    }
}
