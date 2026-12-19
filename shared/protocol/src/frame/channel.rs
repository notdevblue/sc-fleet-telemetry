//! Envelope channel identifiers.

/// Logical channel inside a wire envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Channel {
    /// Control plane: hello, reauth, heartbeat, kick, demand.
    Ctrl = 0,
    /// Situation-board summary projection.
    Summary = 1,
    /// Discrete events (spawn, downed, seat, alerts).
    Event = 2,
    /// On-demand drill-down detail.
    Detail = 3,
    /// Connection hello.
    Hello = 4,
}

impl Channel {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Ctrl),
            1 => Some(Self::Summary),
            2 => Some(Self::Event),
            3 => Some(Self::Detail),
            4 => Some(Self::Hello),
            _ => None,
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}
