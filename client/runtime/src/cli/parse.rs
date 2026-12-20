//! Parse client process arguments.

use super::error::CliError;
use super::types::Cli;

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
