//! Assemble server and shared crates from CLI and config. No engine logic lives here.

use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::cli::{self, CliError};
use crate::config::ServerConfig;
use crate::listen;

pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = String>,
{
    match cli::parse(args) {
        Ok(cli) => start(cli),
        Err(CliError::Help) => {
            cli::print_help();
            ExitCode::SUCCESS
        }
        Err(CliError::Message(msg)) => {
            eprintln!("server-runtime: {msg}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}

/// Listen on the configured bind address until the process is stopped.
pub fn serve(config: ServerConfig) -> Result<(), String> {
    listen::serve(config, Arc::new(AtomicBool::new(false)))
}

fn start(cli: cli::Cli) -> ExitCode {
    if cli.health {
        println!("ok");
        return ExitCode::SUCCESS;
    }

    match ServerConfig::from_env_and_cli(cli.bind, cli.tick_hz) {
        Ok(config) => match serve(config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(msg) => {
                eprintln!("server-runtime: {msg}");
                ExitCode::from(1)
            }
        },
        Err(msg) => {
            eprintln!("server-runtime: {msg}");
            ExitCode::from(2)
        }
    }
}
