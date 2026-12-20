//! Structured client configuration. Endpoint default comes from the adapter.

mod client;
mod env;
mod error;
mod load;

pub use client::ClientConfig;
pub use error::ConfigError;
