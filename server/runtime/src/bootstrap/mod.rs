//! Assemble server and shared crates from CLI and config. No engine logic lives here.

mod run;
mod serve;
mod start;

pub use run::run;
pub use serve::{serve, serve_with_ready};
