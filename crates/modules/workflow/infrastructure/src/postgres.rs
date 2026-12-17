use async_trait::async_trait;
use omniflow_kernel::UserId;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use workflow_application::{FlowRepository, RepositoryError};
use workflow_domain::{Flow, FlowId, Step};

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator.run(pool).await
}

pub struct PgFlowRepository {
    pool: PgPool,
}

impl PgFlowRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn hydrate(&self, row: PgRow) -> Result<Flow, RepositoryError> {
        let id: uuid::Uuid = row.try_get("id").map_err(failure)?;
        let steps = sqlx::query(
            "SELECT title, done FROM workflow_steps WHERE flow_id = $1 ORDER BY position",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(failure)?
        .into_iter()
        .map(|step| {
            Ok(Step {
                title: step.try_get("title").map_err(failure)?,
                done: step.try_get("done").map_err(failure)?,
            })
        })
        .collect::<Result<Vec<_>, RepositoryError>>()?;

        Ok(Flow::restore(
            FlowId(id),
            UserId(row.try_get("owner_id").map_err(failure)?),
            row.try_get("name").map_err(failure)?,
            steps,
            row.try_get("version").map_err(failure)?,
        ))
    }
}

fn failure(error: sqlx::Error) -> RepositoryError {
    RepositoryError::Unavailable(error.to_string())
}

#[async_trait]
impl FlowRepository for PgFlowRepository {
    async fn insert(&self, flow: &Flow) -> Result<(), RepositoryError> {
        // New flows never have steps yet.
        sqlx::query(
            "INSERT INTO workflow_flows (id, owner_id, name, version) VALUES ($1, $2, $3, $4)",
        )
        .bind(flow.id().0)
        .bind(flow.owner().0)
        .bind(flow.name())
        .bind(flow.version())
        .execute(&self.pool)
        .await
        .map_err(failure)?;
        Ok(())
    }

    async fn update(&self, flow: &Flow) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await.map_err(failure)?;
        let updated = sqlx::query(
            "UPDATE workflow_flows SET name = $1, version = version + 1 \
             WHERE id = $2 AND version = $3",
        )
        .bind(flow.name())
        .bind(flow.id().0)
        .bind(flow.version())
        .execute(&mut *tx)
        .await
        .map_err(failure)?;
        if updated.rows_affected() == 0 {
            return Err(RepositoryError::Stale);
        }

        sqlx::query("DELETE FROM workflow_steps WHERE flow_id = $1")
            .bind(flow.id().0)
            .execute(&mut *tx)
            .await
            .map_err(failure)?;
        for (position, step) in flow.steps().iter().enumerate() {
            sqlx::query(
                "INSERT INTO workflow_steps (flow_id, position, title, done) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(flow.id().0)
            .bind(position as i32)
            .bind(&step.title)
            .bind(step.done)
            .execute(&mut *tx)
            .await
            .map_err(failure)?;
        }
        tx.commit().await.map_err(failure)
    }

    async fn find(&self, id: FlowId) -> Result<Option<Flow>, RepositoryError> {
        let row =
            sqlx::query("SELECT id, owner_id, name, version FROM workflow_flows WHERE id = $1")
                .bind(id.0)
                .fetch_optional(&self.pool)
                .await
                .map_err(failure)?;
        match row {
            Some(row) => self.hydrate(row).await.map(Some),
            None => Ok(None),
        }
    }

    async fn list_by_owner(&self, owner: UserId) -> Result<Vec<Flow>, RepositoryError> {
        let rows = sqlx::query(
            "SELECT id, owner_id, name, version FROM workflow_flows \
             WHERE owner_id = $1 ORDER BY created_at DESC",
        )
        .bind(owner.0)
        .fetch_all(&self.pool)
        .await
        .map_err(failure)?;
        let mut flows = Vec::with_capacity(rows.len());
        for row in rows {
            flows.push(self.hydrate(row).await?);
        }
        Ok(flows)
    }
}
