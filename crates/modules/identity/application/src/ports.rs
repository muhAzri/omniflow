//! Outbound ports. Adapters implement these; use cases only see the traits.

use async_trait::async_trait;
use identity_domain::{Email, User};
use omniflow_kernel::UserId;

#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// A uniqueness rule was violated by the storage.
    #[error("conflict")]
    Conflict,
    #[error("infrastructure failure: {0}")]
    Unavailable(String),
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Must return `PortError::Conflict` when the email is already taken.
    async fn insert(&self, user: &User) -> Result<(), PortError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, PortError>;
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, PortError>;
}

#[derive(Clone, Debug)]
pub struct Session {
    pub token_digest: String,
    pub user_id: UserId,
    pub expires_at: i64,
}

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn insert(&self, session: &Session) -> Result<(), PortError>;
    async fn find(&self, token_digest: &str) -> Result<Option<Session>, PortError>;
    async fn delete(&self, token_digest: &str) -> Result<(), PortError>;
}

#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, plain: &str) -> Result<String, PortError>;
    async fn verify(&self, plain: &str, hash: &str) -> Result<bool, PortError>;
}

pub trait TokenService: Send + Sync {
    /// A new unguessable session token.
    fn generate(&self) -> String;
    /// What gets stored, so that a database leak does not leak sessions.
    fn digest(&self, token: &str) -> String;
}
