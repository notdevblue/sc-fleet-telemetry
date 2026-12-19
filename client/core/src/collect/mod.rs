//! Collector trait for a local or mock telemetry source.

/// Opaque bytes collected from a source before decoding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RawFrame {
    pub bytes: Vec<u8>,
}

/// Collection failures that do not inspect game-specific fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectError {
    Unavailable,
    Disconnected,
}

/// Pulls the next source frame. Adapters implement this for a concrete game.
pub trait Collector {
    fn collect(&mut self) -> Result<RawFrame, CollectError>;
}
