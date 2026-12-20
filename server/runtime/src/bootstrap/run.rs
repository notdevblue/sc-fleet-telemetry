//! Process entry: parse CLI, then health-check or start the listener.

use std::process::ExitCode;

use super::start::start;
use crate::cli::{self, CliParse};

pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = String>,
{
    match cli::parse(args) {
        Ok(CliParse::Run(cli)) => start(cli),
        Ok(CliParse::Help) => {
            cli::print_help();
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("server-runtime: {err}");
            cli::print_help();
            ExitCode::from(2)
        }
    }
}
