//! Client process entry. CLI, config, and bootstrap live in the library crate.

use std::process::ExitCode;

fn main() -> ExitCode {
    client_runtime::run(std::env::args().skip(1))
}
