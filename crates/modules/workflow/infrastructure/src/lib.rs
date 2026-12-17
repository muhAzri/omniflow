//! Workflow adapters.

mod memory;
#[cfg(feature = "postgres")]
pub mod postgres;

pub use memory::InMemoryFlowRepository;
