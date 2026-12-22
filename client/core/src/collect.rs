//! Collector trait for a local or mock telemetry source.

use shared_error::Result;

/// Opaque bytes collected from a source before decoding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RawFrame {
    pub bytes: Vec<u8>,
}

/// Pulls the next source frame. Adapters implement this for a concrete game.
pub trait Collector {
    fn collect(&mut self) -> Result<RawFrame>;
}
