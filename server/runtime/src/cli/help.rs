//! Server CLI help text.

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

Environment:
  LIVE_BIND             Listen address (default from ServerConfig)
  LIVE_TICKET_SECRET    HMAC ticket secret; required to start the listener
  LIVE_TICK_HZ          Room tick rate
"
    );
}
