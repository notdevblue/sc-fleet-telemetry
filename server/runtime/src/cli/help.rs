//! Server CLI help text.

use crate::config::{ENV_BIND, ENV_TICKET_SECRET, ENV_TICK_HZ};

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
