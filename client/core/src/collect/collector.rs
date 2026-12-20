//! Collector trait for a local or mock telemetry source.

use super::error::CollectError;
use super::frame::RawFrame;

/// Pulls the next source frame. Adapters implement this for a concrete game.
pub trait Collector {
    fn collect(&mut self) -> Result<RawFrame, CollectError>;
}
