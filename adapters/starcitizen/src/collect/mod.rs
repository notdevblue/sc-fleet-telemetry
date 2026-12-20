//! Star Citizen collector skeleton. Live gRPC subscribe lands in a later phase.

use client_core::{Collector, RawFrame};
use shared_error::{Error, Result};

/// Collector that yields mock frames or will later read the local gRPC stream.
#[derive(Debug, Clone)]
pub struct StarCitizenCollector {
    mock: bool,
}

impl StarCitizenCollector {
    pub fn new(mock: bool) -> Self {
        Self { mock }
    }

    pub fn is_mock(&self) -> bool {
        self.mock
    }
}

impl Collector for StarCitizenCollector {
    fn collect(&mut self) -> Result<RawFrame> {
        if self.mock {
            Ok(RawFrame { bytes: Vec::new() })
        } else {
            Err(Error::disconnected("collector unavailable"))
        }
    }
}
