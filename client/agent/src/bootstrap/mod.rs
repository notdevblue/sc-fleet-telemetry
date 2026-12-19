//! Assemble shared wire and client crates. No client domain rules live here.

use std::process::ExitCode;

use relay_wire::PROTOCOL_VERSION;
use sc_telemetry_norm::AGENT_ONLY;

use crate::cli::{self, CliError};
use crate::config::AgentConfig;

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
            eprintln!("sc-fleet-agent: {msg}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}

fn start(cli: cli::Cli) -> ExitCode {
    match AgentConfig::from_env_and_cli(cli.mock, cli.endpoint) {
        Ok(config) => {
            println!(
                "agent skeleton: schema {}, wire v{}, stream {}Hz, agent_only={}",
                config.schema_tag, PROTOCOL_VERSION, config.stream_hz, AGENT_ONLY
            );
            if config.mock {
                println!("mode: mock (no game connection)");
            } else {
                println!("mode: live endpoint {}", config.endpoint);
            }
            println!(
                "gRPC subscribe, share filter, and uplink are not implemented in this skeleton"
            );
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("sc-fleet-agent: {msg}");
            ExitCode::from(2)
        }
    }
}
