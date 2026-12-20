//! Public listener entry used by the binary and later local process wiring.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::config::ServerConfig;
use crate::listen::{self, ListenError};

/// Listen on the configured bind address until the process is stopped.
pub fn serve(config: ServerConfig) -> Result<(), ListenError> {
    listen::serve(config, Arc::new(AtomicBool::new(false)), None)
}

/// Same as [`serve`], and notify `ready` with the bound address after listen.
pub fn serve_with_ready(
    config: ServerConfig,
    shutdown: Arc<AtomicBool>,
    ready: Option<Sender<std::net::SocketAddr>>,
) -> Result<(), ListenError> {
    listen::serve(config, shutdown, ready)
}
