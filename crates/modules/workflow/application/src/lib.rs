//! Workflow use cases and the port they need.

use std::sync::Arc;

use async_trait::async_trait;
use omniflow_kernel::{RuleViolation, UserId};
use workflow_domain::{Flow, FlowId};

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    /// The flow changed since it was loaded.
    #[error("stale version")]
    Stale,
    #[error("infrastructure failure: {0}")]
    Unavailable(String),
}

#[async_trait]
pub trait FlowRepository: Send + Sync {
    async fn insert(&self, flow: &Flow) -> Result<(), RepositoryError>;
    /// Saves only if the stored version still equals `flow.version()`.
    async fn update(&self, flow: &Flow) -> Result<(), RepositoryError>;
    async fn find(&self, id: FlowId) -> Result<Option<Flow>, RepositoryError>;
    async fn list_by_owner(&self, owner: UserId) -> Result<Vec<Flow>, RepositoryError>;
}

#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error(transparent)]
    Rule(#[from] RuleViolation),
    #[error("Alur tidak ditemukan")]
    NotFound,
    #[error("Alur baru saja diubah, muat ulang lalu coba lagi")]
    Stale,
    #[error("infrastructure failure: {0}")]
    Unavailable(String),
}

impl From<RepositoryError> for WorkflowError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::Stale => Self::Stale,
            RepositoryError::Unavailable(message) => Self::Unavailable(message),
        }
    }
}

pub struct WorkflowService {
    flows: Arc<dyn FlowRepository>,
}

impl WorkflowService {
    pub fn new(flows: Arc<dyn FlowRepository>) -> Self {
        Self { flows }
    }

    pub async fn create(&self, owner: UserId, name: &str) -> Result<Flow, WorkflowError> {
        let flow = Flow::create(owner, name)?;
        self.flows.insert(&flow).await?;
        Ok(flow)
    }

    pub async fn list(&self, owner: UserId) -> Result<Vec<Flow>, WorkflowError> {
        Ok(self.flows.list_by_owner(owner).await?)
    }

    /// Someone else's flow is reported as missing, so ids cannot be probed.
    pub async fn get(&self, owner: UserId, id: FlowId) -> Result<Flow, WorkflowError> {
        self.flows
            .find(id)
            .await?
            .filter(|flow| flow.owner() == owner)
            .ok_or(WorkflowError::NotFound)
    }

    pub async fn add_step(
        &self,
        owner: UserId,
        id: FlowId,
        title: &str,
    ) -> Result<Flow, WorkflowError> {
        let mut flow = self.get(owner, id).await?;
        flow.add_step(title)?;
        self.flows.update(&flow).await?;
        self.get(owner, id).await
    }

    pub async fn complete_next_step(
        &self,
        owner: UserId,
        id: FlowId,
    ) -> Result<Flow, WorkflowError> {
        let mut flow = self.get(owner, id).await?;
        flow.complete_next_step()?;
        self.flows.update(&flow).await?;
        self.get(owner, id).await
    }
}
