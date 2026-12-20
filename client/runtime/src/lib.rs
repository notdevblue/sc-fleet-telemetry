//! Client composition root library. CLI, config, and the WebSocket session.
//!
//! This crate assembles `client-core`, `shared/*`, and collect adapters.
//! It must not depend on `server/*`; local demos connect over the wire.

pub mod bootstrap;
pub mod cli;
pub mod config;
pub mod session;

pub use bootstrap::run;
pub use config::ClientConfig;
pub use session::{CollectingSink, LiveSession, SessionError, SessionTarget};
