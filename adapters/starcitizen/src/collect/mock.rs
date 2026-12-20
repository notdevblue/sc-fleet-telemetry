//! Mock telemetry source that needs no game process.

use client_core::{CollectError, TelemetrySource, UplinkSample};
use shared_protocol::{Channel, MessageKind};

use super::payload::mock_summary_bytes;

/// Synthetic publisher source for local end-to-end runs.
#[derive(Debug, Clone, Default)]
pub struct MockTelemetrySource {
    seq: u32,
}

impl MockTelemetrySource {
    pub fn new() -> Self {
        Self { seq: 0 }
    }
}

impl TelemetrySource for MockTelemetrySource {
    fn next_sample(&mut self) -> Result<UplinkSample, CollectError> {
        self.seq = self.seq.saturating_add(1);
        Ok(UplinkSample {
            kind: MessageKind::PubSummary,
            channel: Channel::Summary,
            payload: mock_summary_bytes(self.seq),
            privacy_applied: true,
        })
    }
}
