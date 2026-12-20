//! CLI dispatch after parse: health check or configured listener.

use std::process::ExitCode;

use super::serve::serve;
use crate::cli;
use crate::config::ServerConfig;

pub fn start(cli: cli::Cli) -> ExitCode {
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
