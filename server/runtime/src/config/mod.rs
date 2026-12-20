//! Structured server configuration and the only runtime default table.

mod defaults;
mod env;
mod load;
mod server;

pub use defaults::*;
pub use server::ServerConfig;
