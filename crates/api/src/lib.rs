//! Inbound HTTP adapter. Dioxus server functions give the client a typed stub
//! and the server a route, from a single definition.

pub mod auth;
pub mod flows;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "server")]
pub use server::{AppState, HttpSettings};
