use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use identity_application::ports::{PortError, Session, SessionRepository, UserRepository};
use identity_domain::{Email, User};
use omniflow_kernel::UserId;

/// Non-persistent storage for development and tests.
#[derive(Default)]
pub struct InMemoryIdentityStore {
    users: Mutex<HashMap<UserId, User>>,
    sessions: Mutex<HashMap<String, Session>>,
}

#[async_trait]
impl UserRepository for InMemoryIdentityStore {
    async fn insert(&self, user: &User) -> Result<(), PortError> {
        let mut users = self.users.lock().unwrap();
        if users.values().any(|u| u.email == user.email) {
            return Err(PortError::Conflict);
        }
        users.insert(user.id, user.clone());
        Ok(())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, PortError> {
        let users = self.users.lock().unwrap();
        Ok(users.values().find(|u| &u.email == email).cloned())
    }

    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, PortError> {
        Ok(self.users.lock().unwrap().get(&id).cloned())
    }
}

#[async_trait]
impl SessionRepository for InMemoryIdentityStore {
    async fn insert(&self, session: &Session) -> Result<(), PortError> {
        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(session.token_digest.clone(), session.clone());
        Ok(())
    }

    async fn find(&self, token_digest: &str) -> Result<Option<Session>, PortError> {
        Ok(self.sessions.lock().unwrap().get(token_digest).cloned())
    }

    async fn delete(&self, token_digest: &str) -> Result<(), PortError> {
        self.sessions.lock().unwrap().remove(token_digest);
        Ok(())
    }
}
