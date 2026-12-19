//! Client CLI parsing.

use adapter_starcitizen::DEFAULT_GRPC_ENDPOINT;

/// Parsed client command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub mock: bool,
    pub endpoint: Option<String>,
}

/// CLI parse outcome.
#[derive(Debug)]
pub enum CliError {
    Help,
    Message(String),
}

pub fn parse<I>(args: I) -> Result<Cli, CliError>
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
                    CliError::Message("--endpoint requires a host:port value".into())
                })?);
            }
            "--help" | "-h" => return Err(CliError::Help),
            other => {
                return Err(CliError::Message(format!("unknown argument: {other}")));
            }
        }
    }

    Ok(Cli { mock, endpoint })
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
