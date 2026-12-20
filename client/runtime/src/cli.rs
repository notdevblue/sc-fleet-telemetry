//! Client CLI parsing.

use adapter_starcitizen::DEFAULT_GRPC_ENDPOINT;
use shared_error::{Error, Result};

/// Parsed client command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub mock: bool,
    pub endpoint: Option<String>,
}

/// CLI parse outcome. `--help` is control flow, not a failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliParse {
    Help,
    Run(Cli),
}

pub fn parse<I>(args: I) -> Result<CliParse>
where
    I: IntoIterator<Item = String>,
{
    let mut mock = false;
    let mut endpoint = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mock" => mock = true,
            "--endpoint" => {
                endpoint = Some(args.next().ok_or_else(|| {
                    Error::invalid_input("--endpoint requires a host:port value")
                })?);
            }
            "--help" | "-h" => return Ok(CliParse::Help),
            other => {
                return Err(Error::invalid_input(format!("unknown argument: {other}")));
            }
        }
    }

    Ok(CliParse::Run(Cli { mock, endpoint }))
}

pub fn print_help() {
    println!(
        "\
client-runtime — local client composition root

Usage:
  client-runtime --mock
  client-runtime --endpoint HOST:PORT

Options:
  --mock               Use mock frames; do not connect to the game
  --endpoint HOST:PORT Local source endpoint (default {DEFAULT_GRPC_ENDPOINT})
  -h, --help           Show this help
"
    );
}
