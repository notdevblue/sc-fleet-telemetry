//! Client runtime defaults. This is the only place these numbers are defined.

/// Client version advertised in Hello.
pub const DEFAULT_CLIENT_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Read timeout while waiting for Hello downlink or a broadcast frame.
pub const DEFAULT_READ_TIMEOUT_MS: u64 = 2_000;
/// Idle gap that ends join-snapshot drain.
pub const DEFAULT_SNAPSHOT_IDLE_MS: u64 = 150;
/// How long subscribe waits for a matching broadcast.
pub const DEFAULT_SUBSCRIBE_WAIT_MS: u64 = 3_000;
