//! Drill-down subscribe / unsubscribe / demand messages.

use shared_types::SlotId;

/// Viewer asks to drill into one member slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailSubscribe {
    pub member_slot: SlotId,
}

/// Viewer leaves drill-down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailUnsubscribe {
    pub member_slot: SlotId,
}

/// Server tells a publisher to start or stop the detail stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailDemand {
    pub enabled: bool,
}
