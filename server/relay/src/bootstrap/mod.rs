//! Assemble server and shared crates from CLI and config. No engine logic lives here.

use std::process::ExitCode;

use relay_core::{RelayEngine, SkeletonEngine};
use relay_wire::{HEADER_LEN, PROTOCOL_VERSION};

use crate::cli::{self, CliError};
use crate::config::RelayConfig;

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
            eprintln!("sc-fleet-relay: {msg}");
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

    match RelayConfig::from_env_and_cli(cli.bind, cli.tick_hz) {
        Ok(config) => {
            let engine = SkeletonEngine::new(config.limits);
            println!(
                "relay skeleton: bind {}, tick {}Hz, protocol v{}, header {}B, rooms cap {}",
                config.bind,
                engine.limits().tick_hz,
                PROTOCOL_VERSION,
                HEADER_LEN,
                engine.limits().max_rooms
            );
            println!(
                "runtime bind, ticket verify, and fan-out are not implemented in this skeleton"
            );
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("sc-fleet-relay: {msg}");
            ExitCode::from(2)
        }
    }
}
