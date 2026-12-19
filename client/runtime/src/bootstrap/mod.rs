//! Assemble client, adapter, and shared crates. No adapter domain rules live here.

use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use adapter_starcitizen::{StarCitizenCollector, CLIENT_ONLY};
use client_core::Collector;
use shared_protocol::PROTOCOL_VERSION;

use crate::cli::{self, CliError};
use crate::config::ClientConfig;
use crate::session;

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
            eprintln!("client-runtime: {msg}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}

/// Run one live socket session until `stop` is set.
pub fn run_live(config: ClientConfig, stop: Arc<AtomicBool>) -> Result<(), String> {
    session::run_live(&config, stop)
}

fn start(cli: cli::Cli) -> ExitCode {
    match ClientConfig::from_env_and_cli(
        cli.mock,
        cli.endpoint,
        cli.server,
        cli.role,
        cli.room,
        cli.name,
    ) {
        Ok(config) => {
            if config.server.is_some() {
                match run_live(config, Arc::new(AtomicBool::new(false))) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(msg) => {
                        eprintln!("client-runtime: {msg}");
                        ExitCode::from(1)
                    }
                }
            } else {
                skeleton(config)
            }
        }
        Err(msg) => {
            eprintln!("client-runtime: {msg}");
            ExitCode::from(2)
        }
    }
}

fn skeleton(config: ClientConfig) -> ExitCode {
    let mut collector = StarCitizenCollector::new(config.mock);
    println!(
        "client skeleton: schema {}, wire v{}, stream {}Hz, client_only={}",
        config.schema_tag, PROTOCOL_VERSION, config.stream_hz, CLIENT_ONLY
    );
    if config.mock {
        let _ = collector.collect();
        println!("mode: mock (no game connection)");
    } else {
        println!("mode: live endpoint {}", config.endpoint);
    }
    println!("pass --server HOST:PORT to open the local relay loop");
    ExitCode::SUCCESS
}
