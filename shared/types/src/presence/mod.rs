//! Slot presence advertised to viewers and tracked by the server engine.

/// Slot presence advertised to viewers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PresenceState {
    Live = 1,
    Stale = 2,
    Disconnected = 3,
    Left = 4,
}
