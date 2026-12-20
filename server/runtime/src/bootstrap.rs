//! Assemble server and shared crates from CLI and config. No engine logic lives here.

use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use shared_error::Result;

use crate::cli::{self, CliParse};
use crate::config::ServerConfig;
use crate::listen;

pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = String>,
{
    match cli::parse(args) {
        Ok(CliParse::Run(cli)) => start(cli),
        Ok(CliParse::Help) => {
            cli::print_help();
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("server-runtime: {err}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}

fn start(cli: cli::Cli) -> ExitCode {
    if cli.health {
        println!("ok");
        return ExitCode::SUCCESS;
    }

    match ServerConfig::from_env_and_cli(cli.bind, cli.tick_hz) {
        Ok(config) => match serve(config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("server-runtime: {err}");
                ExitCode::from(1)
            }
        },
        Err(err) => {
            eprintln!("server-runtime: {err}");
            ExitCode::from(2)
        }
    }
}

/// Listen on the configured bind address until the process is stopped.
pub fn serve(config: ServerConfig) -> Result<()> {
    listen::serve(config, Arc::new(AtomicBool::new(false)), None)
}

/// Same as [`serve`], and notify `ready` with the bound address after listen.
pub fn serve_with_ready(
    config: ServerConfig,
    shutdown: Arc<AtomicBool>,
    ready: Option<Sender<std::net::SocketAddr>>,
) -> Result<()> {
    listen::serve(config, shutdown, ready)
}
