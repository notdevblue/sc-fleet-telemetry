//! Server CLI parsing. Does not load engine defaults.

/// Parsed server command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub health: bool,
    pub bind: Option<String>,
    pub tick_hz: Option<u32>,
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
                        .ok_or_else(|| CliError::Message("--bind requires host:port".into()))?,
                );
            }
            "--tick-hz" => {
                let raw = args
                    .next()
                    .ok_or_else(|| CliError::Message("--tick-hz requires a number".into()))?;
                tick_hz =
                    Some(raw.parse().map_err(|_| {
                        CliError::Message(format!("invalid --tick-hz value: {raw}"))
                    })?);
            }
            "--help" | "-h" => return Err(CliError::Help),
            other => {
                return Err(CliError::Message(format!("unknown argument: {other}")));
            }
        }
    }

    Ok(Cli {
        health,
        bind,
        tick_hz,
    })
}

pub fn print_help() {
    println!(
        "\
server-runtime — dump server composition root

Usage:
  server-runtime [--health] [--bind HOST:PORT] [--tick-hz N]

Options:
  --health       Print ok and exit (container health check)
  --bind ADDR    Override LIVE_BIND
  --tick-hz N    Override LIVE_TICK_HZ
  -h, --help     Show this help
"
    );
}
