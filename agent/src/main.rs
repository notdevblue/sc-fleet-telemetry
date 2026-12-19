//! Local agent skeleton.
//!
//! Later phases will subscribe to official game telemetry on localhost,
//! normalize, apply the share profile, and uplink summaries. This binary
//! only parses `--mock` / `--endpoint` and reports the schema pin.

use std::env;
use std::process::ExitCode;

use telemetry_norm::AGENT_ONLY;
use telemetry_schema::{DEFAULT_GRPC_ENDPOINT, SCHEMA_TAG};
use telemetry_wire::PROTOCOL_VERSION;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Cli {
    mock: bool,
    endpoint: String,
}

fn main() -> ExitCode {
    match parse_cli(env::args().skip(1)) {
        Ok(cli) => {
            println!(
                "agent skeleton: schema {SCHEMA_TAG}, wire v{PROTOCOL_VERSION}, agent_only={AGENT_ONLY}"
            );
            if cli.mock {
                println!("mode: mock (no game connection)");
            } else {
                println!("mode: live endpoint {}", cli.endpoint);
            }
            println!("gRPC subscribe, share filter, and uplink are not implemented in this skeleton");
            ExitCode::SUCCESS
        }
        Err(ParseError::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Err(ParseError::Message(msg)) => {
            eprintln!("agent: {msg}");
            print_help();
            ExitCode::from(2)
        }
    }
}

#[derive(Debug)]
enum ParseError {
    Help,
    Message(String),
}

fn parse_cli<I>(args: I) -> Result<Cli, ParseError>
where
    I: IntoIterator<Item = String>,
{
    let mut mock = false;
    let mut endpoint = DEFAULT_GRPC_ENDPOINT.to_string();
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mock" => mock = true,
            "--endpoint" => {
                let value = args.next().ok_or_else(|| {
                    ParseError::Message("--endpoint requires a host:port value".into())
                })?;
                endpoint = value;
            }
            "--help" | "-h" => return Err(ParseError::Help),
            other => {
                return Err(ParseError::Message(format!("unknown argument: {other}")));
            }
        }
    }

    Ok(Cli { mock, endpoint })
}

fn print_help() {
    println!(
        "\
agent — local fleet telemetry agent skeleton

Usage:
  agent --mock
  agent --endpoint 127.0.0.1:2942

Options:
  --mock               Use mock frames; do not connect to the game
  --endpoint HOST:PORT Local telemetry gRPC endpoint (default {DEFAULT_GRPC_ENDPOINT})
  -h, --help           Show this help
"
    );
}
