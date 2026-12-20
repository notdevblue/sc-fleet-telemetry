//! Server composition root library. CLI, config, and the WebSocket listener.
//!
//! Later local wiring can start this process or call [`serve`] / [`serve_with_ready`].
//! Client crates must not depend on this library; they connect over the wire.

pub mod bootstrap;
pub mod cli;
pub mod config;
mod listen;

pub use bootstrap::{run, serve, serve_with_ready};
pub use cli::CliError;
pub use config::{ConfigError, ServerConfig};
pub use listen::ListenError;
