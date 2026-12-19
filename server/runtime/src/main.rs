//! Server process entry. CLI, config, and bootstrap live in sibling modules.

mod bootstrap;
mod cli;
mod config;

use std::process::ExitCode;

fn main() -> ExitCode {
    bootstrap::run(std::env::args().skip(1))
}
