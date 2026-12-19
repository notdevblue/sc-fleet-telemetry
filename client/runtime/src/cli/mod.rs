//! Client CLI parsing.

use adapter_starcitizen::DEFAULT_GRPC_ENDPOINT;

/// Parsed client command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub mock: bool,
    pub endpoint: Option<String>,
    pub server: Option<String>,
    pub role: Option<String>,
    pub room: Option<String>,
    pub name: Option<String>,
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
    let mut server = None;
    let mut role = None;
    let mut room = None;
    let mut name = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mock" => mock = true,
            "--endpoint" => {
                endpoint = Some(args.next().ok_or_else(|| {
                    CliError::Message("--endpoint requires a host:port value".into())
                })?);
            }
            "--server" => {
                server = Some(args.next().ok_or_else(|| {
                    CliError::Message("--server requires a host:port value".into())
                })?);
            }
            "--role" => {
                role = Some(
                    args.next()
                        .ok_or_else(|| CliError::Message("--role requires pub or sub".into()))?,
                );
            }
            "--room" => {
                room = Some(
                    args.next()
                        .ok_or_else(|| CliError::Message("--room requires an id".into()))?,
                );
            }
            "--name" => {
                name = Some(
                    args.next()
                        .ok_or_else(|| CliError::Message("--name requires a callsign".into()))?,
                );
            }
            "--help" | "-h" => return Err(CliError::Help),
            other => {
                return Err(CliError::Message(format!("unknown argument: {other}")));
            }
        }
    }

    Ok(Cli {
        mock,
        endpoint,
        server,
        role,
        room,
        name,
    })
}

pub fn print_help() {
    println!(
        "\
client-runtime — local client composition root

Usage:
  client-runtime --mock
  client-runtime --mock --server HOST:PORT [--role pub|sub]
  client-runtime --endpoint HOST:PORT

Options:
  --mock               Use mock frames; do not connect to the game
  --server HOST:PORT   Relay address for the local socket loop
  --role pub|sub       Publisher uplink or viewer downlink (default: pub with --mock)
  --room ID            Room id placed in Hello and the local ticket
  --name CALLSIGN      Display name for local console output
  --endpoint HOST:PORT Local source endpoint (default {DEFAULT_GRPC_ENDPOINT})
  -h, --help           Show this help
"
    );
}
