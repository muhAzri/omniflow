//! Identity adapters: in-memory, PostgreSQL, Argon2 and token generation.

mod memory;
#[cfg(feature = "postgres")]
pub mod postgres;
mod security;

pub use memory::InMemoryIdentityStore;
pub use security::{Argon2Hasher, RandomTokenService};
