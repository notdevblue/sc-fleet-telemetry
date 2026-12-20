//! Server CLI parsing. Does not load engine defaults.

use shared_error::{Error, Result};

use crate::config::{ENV_BIND, ENV_TICKET_SECRET, ENV_TICK_HZ};

/// Parsed server command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub health: bool,
    pub bind: Option<String>,
    pub tick_hz: Option<u32>,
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
    let mut health = false;
    let mut bind = None;
    let mut tick_hz = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--health" => health = true,
            "--bind" => {
                bind = Some(
                    args.next()
                        .ok_or_else(|| Error::invalid_input("--bind requires host:port"))?,
                );
            }
            "--tick-hz" => {
                let raw = args
                    .next()
                    .ok_or_else(|| Error::invalid_input("--tick-hz requires a number"))?;
                tick_hz = Some(raw.parse().map_err(|_| {
                    Error::invalid_input(format!("invalid --tick-hz value: {raw}"))
                })?);
            }
            "--help" | "-h" => return Ok(CliParse::Help),
            other => {
                return Err(Error::invalid_input(format!("unknown argument: {other}")));
            }
        }
    }

    Ok(CliParse::Run(Cli {
        health,
        bind,
        tick_hz,
    }))
}

pub fn print_help() {
    println!(
        "\
server-runtime — dump server composition root

Usage:
  server-runtime [--health] [--bind HOST:PORT] [--tick-hz N]

Options:
  --health       Print ok and exit (container health check)
  --bind ADDR    Override {ENV_BIND}
  --tick-hz N    Override {ENV_TICK_HZ}
  -h, --help     Show this help

Environment:
  {ENV_BIND}             Listen address (default from ServerConfig)
  {ENV_TICKET_SECRET}    HMAC ticket secret; required to start the listener
  {ENV_TICK_HZ}          Room tick rate
"
    );
}
