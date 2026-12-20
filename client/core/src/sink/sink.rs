//! Receive and subscribe sink for decoded downlink envelopes.

use shared_protocol::Envelope;

use super::error::SinkError;

/// Accepts one downlink envelope from a live session.
pub trait FrameSink {
    fn accept(&mut self, envelope: Envelope) -> Result<(), SinkError>;
}
