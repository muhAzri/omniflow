use std::sync::Mutex;

use async_trait::async_trait;
use omniflow_kernel::UserId;
use workflow_application::{FlowRepository, RepositoryError};
use workflow_domain::{Flow, FlowId};

#[derive(Default)]
pub struct InMemoryFlowRepository {
    flows: Mutex<Vec<Flow>>,
}

#[async_trait]
impl FlowRepository for InMemoryFlowRepository {
    async fn insert(&self, flow: &Flow) -> Result<(), RepositoryError> {
        self.flows.lock().unwrap().push(flow.clone());
        Ok(())
    }

    async fn update(&self, flow: &Flow) -> Result<(), RepositoryError> {
        let mut flows = self.flows.lock().unwrap();
        let stored = flows
            .iter_mut()
            .find(|f| f.id() == flow.id() && f.version() == flow.version())
            .ok_or(RepositoryError::Stale)?;
        *stored = Flow::restore(
            flow.id(),
            flow.owner(),
            flow.name().to_owned(),
            flow.steps().to_vec(),
            flow.version() + 1,
        );
        Ok(())
    }

    async fn find(&self, id: FlowId) -> Result<Option<Flow>, RepositoryError> {
        Ok(self
            .flows
            .lock()
            .unwrap()
            .iter()
            .find(|f| f.id() == id)
            .cloned())
    }

    async fn list_by_owner(&self, owner: UserId) -> Result<Vec<Flow>, RepositoryError> {
        let flows = self.flows.lock().unwrap();
        Ok(flows
            .iter()
            .filter(|f| f.owner() == owner)
            .rev()
            .cloned()
            .collect())
    }
}
