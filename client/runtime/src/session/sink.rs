//! In-memory sink that records downlink envelopes for a session.

use client_core::{FrameSink, SinkError};
use shared_protocol::Envelope;

/// Collects accepted downlink frames without inspecting payload meaning.
#[derive(Debug, Default)]
pub struct CollectingSink {
    pub frames: Vec<Envelope>,
}

impl CollectingSink {
    pub fn new() -> Self {
        Self { frames: Vec::new() }
    }
}

impl FrameSink for CollectingSink {
    fn accept(&mut self, envelope: Envelope) -> Result<(), SinkError> {
        self.frames.push(envelope);
        Ok(())
    }
}
