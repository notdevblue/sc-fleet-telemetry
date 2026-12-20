//! Structured client configuration and the only runtime default table.

mod client;
mod defaults;
mod env;
mod load;

pub use client::ClientConfig;
pub use defaults::{
    DEFAULT_CLIENT_VERSION, DEFAULT_READ_TIMEOUT_MS, DEFAULT_SNAPSHOT_IDLE_MS,
    DEFAULT_SUBSCRIBE_WAIT_MS,
};
