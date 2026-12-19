//! Client composition root library. CLI, config, and the local socket loop.

pub mod bootstrap;
pub mod cli;
pub mod config;
mod session;

pub use bootstrap::{run, run_live};
pub use config::ClientConfig;
