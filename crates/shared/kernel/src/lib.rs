//! Shared kernel: the few concepts every module agrees on. Keep it small.

use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Identifier of a user. It lives here so that other modules can refer to an
/// owner without depending on the identity module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
}

/// A broken business rule. The message is safe to show to the end user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct RuleViolation(pub &'static str);

/// Port for reading the current time, so that expiry rules are testable.
pub trait Clock: Send + Sync {
    fn now_unix(&self) -> i64;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or_default()
    }
}
