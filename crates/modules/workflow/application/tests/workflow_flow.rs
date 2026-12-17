use std::sync::Arc;

use omniflow_kernel::UserId;
use workflow_application::{FlowRepository, RepositoryError, WorkflowError, WorkflowService};
use workflow_infrastructure::InMemoryFlowRepository;

#[tokio::test]
async fn only_the_owner_sees_a_flow() {
    let service = WorkflowService::new(Arc::new(InMemoryFlowRepository::default()));
    let owner = UserId::generate();
    let flow = service.create(owner, "Pindahan kantor").await.unwrap();

    let stranger = service.get(UserId::generate(), flow.id()).await;
    assert!(matches!(stranger, Err(WorkflowError::NotFound)));
    assert_eq!(service.list(owner).await.unwrap().len(), 1);
}

#[tokio::test]
async fn stale_writes_are_refused() {
    let repository = Arc::new(InMemoryFlowRepository::default());
    let service = WorkflowService::new(repository.clone());
    let owner = UserId::generate();
    let stale = service.create(owner, "Belanja bulanan").await.unwrap();

    service
        .add_step(owner, stale.id(), "Cek stok dapur")
        .await
        .unwrap();

    let result = repository.update(&stale).await;
    assert!(matches!(result, Err(RepositoryError::Stale)));
}
