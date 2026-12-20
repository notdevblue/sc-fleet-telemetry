//! One-command local demo entry. Starts the server, then runs mock clients.

mod config;
mod run;

use std::process::ExitCode;

fn main() -> ExitCode {
    match run_demo() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("local-demo: {msg}");
            ExitCode::from(1)
        }
    }
}

fn run_demo() -> Result<(), String> {
    let demo = config::DemoConfig::load();
    let server = run::start_server(demo.server.clone())?;
    println!("local-demo server {}", server.endpoint);
    let result = run::run_clients(&server.endpoint, &demo);
    let stop = server.stop();
    result?;
    stop?;
    println!("local-demo ok");
    Ok(())
}
