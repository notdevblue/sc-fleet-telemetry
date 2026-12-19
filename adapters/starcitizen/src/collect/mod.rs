//! Star Citizen collector. Mock mode yields sample summary frames for local loops.

use client_core::{CollectError, Collector, RawFrame};

/// Collector that yields mock frames or will later read the local gRPC stream.
#[derive(Debug, Clone)]
pub struct StarCitizenCollector {
    mock: bool,
    seq: u32,
}

impl StarCitizenCollector {
    pub fn new(mock: bool) -> Self {
        Self { mock, seq: 0 }
    }

    pub fn is_mock(&self) -> bool {
        self.mock
    }
}

impl Collector for StarCitizenCollector {
    fn collect(&mut self) -> Result<RawFrame, CollectError> {
        if self.mock {
            self.seq = self.seq.saturating_add(1);
            let shield = 80u32.saturating_sub(self.seq % 7);
            let text = format!(
                "mock seq={} link=up ship=DemoHull shield=0.{shield:02} hull=0.91",
                self.seq
            );
            Ok(RawFrame {
                bytes: text.into_bytes(),
            })
        } else {
            Err(CollectError::Unavailable)
        }
    }
}
