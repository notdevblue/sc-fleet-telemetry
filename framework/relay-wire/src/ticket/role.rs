//! Publisher / subscriber role carried in claim `role`.

/// Publisher / subscriber role carried in claim `role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TicketRole {
    /// Publisher uplink.
    Pub,
    /// Viewer subscription.
    Sub,
    /// Viewer preview of the caller's own uplink.
    Both,
}

impl TicketRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pub => "pub",
            Self::Sub => "sub",
            Self::Both => "both",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pub" => Some(Self::Pub),
            "sub" => Some(Self::Sub),
            "both" => Some(Self::Both),
            _ => None,
        }
    }
}
