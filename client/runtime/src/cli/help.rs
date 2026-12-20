//! Client CLI help text.

use adapter_starcitizen::DEFAULT_GRPC_ENDPOINT;

pub fn print_help() {
    println!(
        "\
client-runtime — local client composition root

Usage:
  client-runtime --mock
  client-runtime --endpoint HOST:PORT

Options:
  --mock               Use mock frames; do not connect to the game
  --endpoint HOST:PORT Local source endpoint (default {DEFAULT_GRPC_ENDPOINT})
  -h, --help           Show this help
"
    );
}
