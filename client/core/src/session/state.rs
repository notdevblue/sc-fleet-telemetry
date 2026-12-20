//! Mutable session slot, sequence, and phase.

use shared_types::SlotId;

use super::phase::SessionPhase;

/// Domain-neutral session counters. Transport details stay in the runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionState {
    pub phase: SessionPhase,
    pub slot: SlotId,
    pub seq: u32,
}

impl SessionState {
    pub fn new() -> Self {
        Self {
            phase: SessionPhase::Idle,
            slot: SlotId::UNASSIGNED,
            seq: 0,
        }
    }

    pub fn begin_handshake(&mut self) {
        self.phase = SessionPhase::Handshaking;
        self.seq = self.seq.saturating_add(1);
    }

    pub fn mark_live(&mut self, slot: SlotId) {
        self.phase = SessionPhase::Live;
        self.slot = slot;
    }

    pub fn next_seq(&mut self) -> u32 {
        self.seq = self.seq.saturating_add(1);
        self.seq
    }

    pub fn close(&mut self) {
        self.phase = SessionPhase::Closed;
    }
}

impl Default for SessionState {
    fn default() -> Self {
        Self::new()
    }
}
