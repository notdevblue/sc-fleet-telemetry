//! CLI dispatch after parse: load config and print the client skeleton.

use std::process::ExitCode;

use adapter_starcitizen::{StarCitizenCollector, CLIENT_ONLY};
use client_core::Collector;
use shared_protocol::PROTOCOL_VERSION;

use crate::cli;
use crate::config::{ClientConfig, ConfigError};

pub fn start(cli: cli::Cli) -> ExitCode {
    match run_client(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("client-runtime: {err}");
            ExitCode::from(2)
        }
    }
}

fn run_client(cli: cli::Cli) -> Result<(), ConfigError> {
    let config = ClientConfig::from_env_and_cli(cli.mock, cli.endpoint)?;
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
    println!("gRPC subscribe, share filter, and uplink are not implemented in this skeleton");
    Ok(())
}
