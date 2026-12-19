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

impl PresenceState {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Live),
            2 => Some(Self::Stale),
            3 => Some(Self::Disconnected),
            4 => Some(Self::Left),
            _ => None,
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Stale => "stale",
            Self::Disconnected => "disconnected",
            Self::Left => "left",
        }
    }
}
