//! Domain frame, link, and discrete event types. No transport encoding lives here.

/// Whether the local game telemetry stream is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameLink {
    Up,
    Down,
}

/// Placeholder decoded frame until schema codegen lands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomainFrame {
    pub schema_tag: String,
    pub game_link: Option<GameLink>,
    pub bytes: Vec<u8>,
}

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
