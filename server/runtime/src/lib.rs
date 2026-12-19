//! Server composition root library. CLI, config, and the local listener.

pub mod bootstrap;
pub mod cli;
pub mod config;
mod listen;

pub use bootstrap::{run, serve};
pub use config::ServerConfig;
pub use listen::serve_with_ready;
