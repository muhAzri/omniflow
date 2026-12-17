//! Identity use cases.

pub mod ports;

use std::sync::Arc;

use identity_domain::{check_password, DisplayName, Email, User};
use omniflow_kernel::{Clock, RuleViolation, UserId};
use ports::{PasswordHasher, PortError, Session, SessionRepository, TokenService, UserRepository};

pub const SESSION_TTL_SECONDS: i64 = 60 * 60 * 24 * 30;

#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error(transparent)]
    Rule(#[from] RuleViolation),
    #[error("Email sudah terdaftar")]
    EmailTaken,
    #[error("Email atau kata sandi salah")]
    InvalidCredentials,
    #[error("Sesi tidak berlaku, silakan masuk kembali")]
    Unauthenticated,
    #[error(transparent)]
    Port(#[from] PortError),
}

/// What the outside world may know about a user (no password hash).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub id: UserId,
    pub email: String,
    pub name: String,
}

impl From<&User> for Profile {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            email: user.email.as_str().to_owned(),
            name: user.name.as_str().to_owned(),
        }
    }
}

#[derive(Debug)]
pub struct SignedIn {
    pub token: String,
    pub profile: Profile,
}

pub struct IdentityService {
    users: Arc<dyn UserRepository>,
    sessions: Arc<dyn SessionRepository>,
    hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn TokenService>,
    clock: Arc<dyn Clock>,
}

impl IdentityService {
    pub fn new(
        users: Arc<dyn UserRepository>,
        sessions: Arc<dyn SessionRepository>,
        hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn TokenService>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            users,
            sessions,
            hasher,
            tokens,
            clock,
        }
    }

    pub async fn register(
        &self,
        name: &str,
        email: &str,
        password: &str,
    ) -> Result<SignedIn, IdentityError> {
        let name = DisplayName::parse(name)?;
        let email = Email::parse(email)?;
        check_password(password)?;

        let user = User {
            id: UserId::generate(),
            email,
            name,
            password_hash: self.hasher.hash(password).await?,
        };
        self.users
            .insert(&user)
            .await
            .map_err(|error| match error {
                PortError::Conflict => IdentityError::EmailTaken,
                other => other.into(),
            })?;
        self.start_session(&user).await
    }

    pub async fn login(&self, email: &str, password: &str) -> Result<SignedIn, IdentityError> {
        // Same error for "unknown email" and "wrong password".
        let email = Email::parse(email).map_err(|_| IdentityError::InvalidCredentials)?;
        if check_password(password).is_err() {
            return Err(IdentityError::InvalidCredentials);
        }
        let Some(user) = self.users.find_by_email(&email).await? else {
            // Spend the same effort as a real check to limit timing leaks.
            self.hasher.hash(password).await?;
            return Err(IdentityError::InvalidCredentials);
        };
        if !self.hasher.verify(password, &user.password_hash).await? {
            return Err(IdentityError::InvalidCredentials);
        }
        self.start_session(&user).await
    }

    /// Resolves a session token to its user.
    pub async fn authenticate(&self, token: &str) -> Result<Profile, IdentityError> {
        let digest = self.tokens.digest(token);
        let session = self
            .sessions
            .find(&digest)
            .await?
            .ok_or(IdentityError::Unauthenticated)?;
        if session.expires_at <= self.clock.now_unix() {
            self.sessions.delete(&digest).await?;
            return Err(IdentityError::Unauthenticated);
        }
        let user = self
            .users
            .find_by_id(session.user_id)
            .await?
            .ok_or(IdentityError::Unauthenticated)?;
        Ok(Profile::from(&user))
    }

    pub async fn logout(&self, token: &str) -> Result<(), IdentityError> {
        self.sessions.delete(&self.tokens.digest(token)).await?;
        Ok(())
    }

    async fn start_session(&self, user: &User) -> Result<SignedIn, IdentityError> {
        let token = self.tokens.generate();
        let session = Session {
            token_digest: self.tokens.digest(&token),
            user_id: user.id,
            expires_at: self.clock.now_unix() + SESSION_TTL_SECONDS,
        };
        self.sessions.insert(&session).await?;
        Ok(SignedIn {
            token,
            profile: Profile::from(user),
        })
    }
}
