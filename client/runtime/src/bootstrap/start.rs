//! CLI dispatch after parse: load config and report the current client mode.

use std::process::ExitCode;

use adapter_starcitizen::{StarCitizenCollector, CLIENT_ONLY};
use client_core::Collector;
use shared_protocol::PROTOCOL_VERSION;

use crate::cli;
use crate::config::ClientConfig;

pub fn start(cli: cli::Cli) -> ExitCode {
    match ClientConfig::from_env_and_cli(cli.mock, cli.endpoint) {
        Ok(config) => {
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
            println!(
                "gRPC subscribe, share filter, and uplink are not implemented in this skeleton"
            );
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("client-runtime: {msg}");
            ExitCode::from(2)
        }
    }
}
