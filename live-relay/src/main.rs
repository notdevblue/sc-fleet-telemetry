//! Dump relay skeleton.
//!
//! Later phases will bind `/live`, verify HMAC-SHA256 tickets from an external
//! auth server, keep per-member latest buffers, and fan out room ticks.
//! This binary currently prints the wire pin and exits. `--health` is reserved
//! for container health checks.

use std::env;
use std::process::ExitCode;

use telemetry_wire::{HEADER_LEN, PROTOCOL_VERSION, SCHEMA_TAG};

fn main() -> ExitCode {
    let mut health = false;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--health" => health = true,
            "--help" | "-h" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("live-relay: unknown argument: {other}");
                print_help();
                return ExitCode::from(2);
            }
        }
    }

    if health {
        println!("ok");
        return ExitCode::SUCCESS;
    }

    println!(
        "live-relay skeleton: protocol v{PROTOCOL_VERSION}, header {HEADER_LEN}B, schema {SCHEMA_TAG}"
    );
    println!("runtime bind, ticket verify, and fan-out are not implemented in this skeleton");
    ExitCode::SUCCESS
}

fn print_help() {
    println!(
        "\
live-relay — dump relay skeleton

Usage:
  live-relay [--health]

Options:
  --health    Print ok and exit (container health check)
  -h, --help  Show this help
"
    );
}
