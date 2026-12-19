//! Situation-board summary projection. The client emits already-filtered values.

use crate::norm::presence::PresenceMap;

/// Opaque summary bytes ready for the wire envelope. Layout is defined later.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SummaryProjection {
    pub bytes: Vec<u8>,
}

/// Projects a decoded, presence-aware frame into the summary channel payload.
pub trait SummaryProjector {
    type Frame;

    fn project(&self, frame: &Self::Frame, presence: &dyn PresenceMap) -> SummaryProjection;
}

/// MVP summary groups the projector is expected to fill after Phase 0.
pub const MVP_SUMMARY_GROUPS: &[&str] = &[
    "link",
    "location",
    "seat_role",
    "ship_name",
    "shield_hull",
    "hit_misl",
    "quantum_eta",
    "fuel",
    "vitals",
    "downed_death_seat_events",
];
