//! Server CLI parsing. Does not load engine defaults.

use shared_error::{Error, Result};

use super::types::{Cli, CliParse};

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
