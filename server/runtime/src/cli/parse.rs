//! Server CLI parsing. Does not load engine defaults.

use super::error::CliError;
use super::types::Cli;

pub fn parse<I>(args: I) -> Result<Cli, CliError>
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
                        .ok_or(CliError::MissingValue { flag: "--bind" })?,
                );
            }
            "--tick-hz" => {
                let raw = args
                    .next()
                    .ok_or(CliError::MissingValue { flag: "--tick-hz" })?;
                tick_hz = Some(
                    raw.parse()
                        .map_err(|_| CliError::InvalidTickHz { value: raw })?,
                );
            }
            "--help" | "-h" => return Err(CliError::Help),
            other => {
                return Err(CliError::UnknownArgument {
                    arg: other.to_string(),
                });
            }
        }
    }

    Ok(Cli {
        health,
        bind,
        tick_hz,
    })
}
