//! Process entry: parse CLI, then start the client.

use std::process::ExitCode;

use super::start::start;
use crate::cli::{self, CliError};

pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = String>,
{
    match cli::parse(args) {
        Ok(cli) => start(cli),
        Err(CliError::Help) => {
            cli::print_help();
            ExitCode::SUCCESS
        }
        Err(CliError::Message(msg)) => {
            eprintln!("client-runtime: {msg}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}
