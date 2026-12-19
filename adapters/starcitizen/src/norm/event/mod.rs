//! Discrete event extraction from domain frames.

/// Event kinds the MVP situation board cares about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    Spawn,
    Dead,
    Downed,
    Respawn,
    Seat,
    HitAlert,
    MissileAlert,
}

/// One extracted domain event. Sequence numbers are assigned by the client runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainEvent {
    pub kind: EventKind,
}

/// Extracts events from a decoded, presence-aware frame.
pub trait EventExtractor {
    type Frame;

    fn extract(&self, frame: &Self::Frame) -> Vec<DomainEvent>;
}
