//! Assemble server and shared crates from CLI and config. No engine logic lives here.

use std::process::ExitCode;

use server_core::{ServerEngine, SkeletonEngine};
use shared_auth::TICKET_TTL_SECS;
use shared_protocol::{HEADER_LEN, PROTOCOL_VERSION};

use crate::cli::{self, CliError};
use crate::config::ServerConfig;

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

fn start(cli: cli::Cli) -> ExitCode {
    if cli.health {
        println!("ok");
        return ExitCode::SUCCESS;
    }

    match ServerConfig::from_env_and_cli(cli.bind, cli.tick_hz) {
        Ok(config) => {
            let engine = SkeletonEngine::new(config.limits);
            println!(
                "server skeleton: bind {}, tick {}Hz, protocol v{}, header {}B, rooms cap {}, ticket ttl {}s",
                config.bind,
                engine.limits().tick_hz,
                PROTOCOL_VERSION,
                HEADER_LEN,
                engine.limits().max_rooms,
                TICKET_TTL_SECS
            );
            println!(
                "runtime bind, ticket verify, and fan-out are not implemented in this skeleton"
            );
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("server-runtime: {msg}");
            ExitCode::from(2)
        }
    }
}
