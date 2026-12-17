use dioxus::prelude::*;
use omniflow_contracts::FlowDto;

#[cfg(feature = "server")]
use {
    crate::server::{self, AppState},
    dioxus::server::axum::Extension,
    workflow_domain::FlowId,
};

#[cfg(feature = "server")]
fn flow_id(raw: &str) -> Result<FlowId, ServerFnError> {
    uuid::Uuid::parse_str(raw)
        .map(FlowId)
        .map_err(|_| server::error(404, "Alur tidak ditemukan"))
}

#[get("/api/flows", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn list_flows() -> Result<Vec<FlowDto>, ServerFnError> {
    let user = server::current_user(&state, &headers).await?;
    let flows = state
        .workflow
        .list(user.id)
        .await
        .map_err(server::workflow_error)?;
    Ok(flows.iter().map(server::flow_dto).collect())
}

#[post("/api/flows", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn create_flow(name: String) -> Result<FlowDto, ServerFnError> {
    let user = server::current_user(&state, &headers).await?;
    let flow = state
        .workflow
        .create(user.id, &name)
        .await
        .map_err(server::workflow_error)?;
    Ok(server::flow_dto(&flow))
}

#[post("/api/flows/get", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn get_flow(id: String) -> Result<FlowDto, ServerFnError> {
    let user = server::current_user(&state, &headers).await?;
    let flow = state
        .workflow
        .get(user.id, flow_id(&id)?)
        .await
        .map_err(server::workflow_error)?;
    Ok(server::flow_dto(&flow))
}

#[post("/api/flows/steps", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn add_step(id: String, title: String) -> Result<FlowDto, ServerFnError> {
    let user = server::current_user(&state, &headers).await?;
    let flow = state
        .workflow
        .add_step(user.id, flow_id(&id)?, &title)
        .await
        .map_err(server::workflow_error)?;
    Ok(server::flow_dto(&flow))
}

#[post("/api/flows/advance", state: Extension<AppState>, headers: dioxus::fullstack::HeaderMap)]
pub async fn complete_next_step(id: String) -> Result<FlowDto, ServerFnError> {
    let user = server::current_user(&state, &headers).await?;
    let flow = state
        .workflow
        .complete_next_step(user.id, flow_id(&id)?)
        .await
        .map_err(server::workflow_error)?;
    Ok(server::flow_dto(&flow))
}
