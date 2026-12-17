use async_trait::async_trait;
use identity_application::ports::{PortError, Session, SessionRepository, UserRepository};
use identity_domain::{DisplayName, Email, User};
use omniflow_kernel::UserId;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    let mut migrator = sqlx::migrate!("./migrations");
    // Every module owns its migrations but they share one bookkeeping table.
    migrator.set_ignore_missing(true);
    migrator.run(pool).await
}

pub struct PgIdentityStore {
    pool: PgPool,
}

impl PgIdentityStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn failure(error: sqlx::Error) -> PortError {
    match &error {
        sqlx::Error::Database(db) if db.is_unique_violation() => PortError::Conflict,
        _ => PortError::Unavailable(error.to_string()),
    }
}

fn to_user(row: PgRow) -> Result<User, PortError> {
    let corrupt = |e: omniflow_kernel::RuleViolation| PortError::Unavailable(e.to_string());
    Ok(User {
        id: UserId(row.try_get("id").map_err(failure)?),
        email: Email::parse(row.try_get("email").map_err(failure)?).map_err(corrupt)?,
        name: DisplayName::parse(row.try_get("name").map_err(failure)?).map_err(corrupt)?,
        password_hash: row.try_get("password_hash").map_err(failure)?,
    })
}

#[async_trait]
impl UserRepository for PgIdentityStore {
    async fn insert(&self, user: &User) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO identity_users (id, email, name, password_hash) VALUES ($1, $2, $3, $4)",
        )
        .bind(user.id.0)
        .bind(user.email.as_str())
        .bind(user.name.as_str())
        .bind(&user.password_hash)
        .execute(&self.pool)
        .await
        .map_err(failure)?;
        Ok(())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, PortError> {
        sqlx::query("SELECT id, email, name, password_hash FROM identity_users WHERE email = $1")
            .bind(email.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(failure)?
            .map(to_user)
            .transpose()
    }

    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, PortError> {
        sqlx::query("SELECT id, email, name, password_hash FROM identity_users WHERE id = $1")
            .bind(id.0)
            .fetch_optional(&self.pool)
            .await
            .map_err(failure)?
            .map(to_user)
            .transpose()
    }
}

#[async_trait]
impl SessionRepository for PgIdentityStore {
    async fn insert(&self, session: &Session) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO identity_sessions (token_digest, user_id, expires_at) VALUES ($1, $2, $3)",
        )
        .bind(&session.token_digest)
        .bind(session.user_id.0)
        .bind(session.expires_at)
        .execute(&self.pool)
        .await
        .map_err(failure)?;
        Ok(())
    }

    async fn find(&self, token_digest: &str) -> Result<Option<Session>, PortError> {
        let row = sqlx::query(
            "SELECT user_id, expires_at FROM identity_sessions WHERE token_digest = $1",
        )
        .bind(token_digest)
        .fetch_optional(&self.pool)
        .await
        .map_err(failure)?;
        row.map(|row| {
            Ok(Session {
                token_digest: token_digest.to_owned(),
                user_id: UserId(row.try_get("user_id").map_err(failure)?),
                expires_at: row.try_get("expires_at").map_err(failure)?,
            })
        })
        .transpose()
    }

    async fn delete(&self, token_digest: &str) -> Result<(), PortError> {
        sqlx::query("DELETE FROM identity_sessions WHERE token_digest = $1")
            .bind(token_digest)
            .execute(&self.pool)
            .await
            .map_err(failure)?;
        Ok(())
    }
}
