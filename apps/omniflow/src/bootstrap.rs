//! Composition root: the only place that knows which adapter fills which port.

use std::sync::Arc;

use dioxus::prelude::*;
use dioxus::server::axum::{Extension, Router};
use identity_application::ports::{SessionRepository, UserRepository};
use identity_application::IdentityService;
use identity_infrastructure::{Argon2Hasher, InMemoryIdentityStore, RandomTokenService};
use omniflow_api::{AppState, HttpSettings};
use omniflow_kernel::SystemClock;
use workflow_application::{FlowRepository, WorkflowService};
use workflow_infrastructure::InMemoryFlowRepository;

type Stores = (
    Arc<dyn UserRepository>,
    Arc<dyn SessionRepository>,
    Arc<dyn FlowRepository>,
);

pub async fn router() -> Result<Router, anyhow::Error> {
    // `dioxus::serve` calls this again on hot reload; build the state once so
    // that in-memory data survives.
    static STATE: tokio::sync::OnceCell<AppState> = tokio::sync::OnceCell::const_new();
    let state = STATE.get_or_try_init(build_state).await?.clone();

    Ok(dioxus::server::router(omniflow_ui::App).layer(Extension(state)))
}

async fn build_state() -> Result<AppState, anyhow::Error> {
    dotenvy::dotenv().ok();

    let (users, sessions, flows): Stores = match std::env::var("DATABASE_URL") {
        Ok(url) if !url.is_empty() => postgres_stores(&url).await?,
        _ => {
            tracing::warn!("DATABASE_URL is not set: data is kept in memory only");
            let identity = Arc::new(InMemoryIdentityStore::default());
            (
                identity.clone(),
                identity,
                Arc::new(InMemoryFlowRepository::default()),
            )
        }
    };

    let secure_cookie = std::env::var("COOKIE_SECURE")
        .map(|v| v != "false")
        .unwrap_or(!cfg!(debug_assertions));

    Ok(AppState {
        identity: Arc::new(IdentityService::new(
            users,
            sessions,
            Arc::new(Argon2Hasher),
            Arc::new(RandomTokenService),
            Arc::new(SystemClock),
        )),
        workflow: Arc::new(WorkflowService::new(flows)),
        http: HttpSettings { secure_cookie },
    })
}

async fn postgres_stores(url: &str) -> Result<Stores, anyhow::Error> {
    use identity_infrastructure::postgres::{self as identity, PgIdentityStore};
    use workflow_infrastructure::postgres::{self as workflow, PgFlowRepository};

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(url)
        .await?;
    identity::migrate(&pool).await?;
    workflow::migrate(&pool).await?;

    let store = Arc::new(PgIdentityStore::new(pool.clone()));
    Ok((store.clone(), store, Arc::new(PgFlowRepository::new(pool))))
}
