//! Practical, domain-neutral classification of workspace failures.

use std::fmt;

/// Coarse failure class used by every crate. Call sites match on this instead of
/// crate-local error enums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// Malformed or otherwise unusable caller input.
    InvalidInput,
    /// Missing, unreadable, or invalid runtime configuration.
    Config,
    /// Wire envelope, control payload, or codec failure.
    Protocol,
    /// Ticket, role, or session authorization failure.
    Auth,
    /// A configured ceiling was reached.
    LimitExceeded,
    /// A required room, slot, or other entity was not found.
    NotFound,
    /// The request conflicts with current state, such as a reused ticket id.
    Conflict,
    /// Operating-system or file I/O failure.
    Io,
    /// Socket, WebSocket, or other transport failure.
    Transport,
    /// The peer or source closed or is unavailable.
    Disconnected,
    /// A deadline expired.
    Timeout,
    /// Unexpected internal failure, including poisoned locks.
    Internal,
}

impl ErrorKind {
    /// Stable lowercase label for logs and [`fmt::Display`].
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidInput => "invalid input",
            Self::Config => "config",
            Self::Protocol => "protocol",
            Self::Auth => "auth",
            Self::LimitExceeded => "limit exceeded",
            Self::NotFound => "not found",
            Self::Conflict => "conflict",
            Self::Io => "io",
            Self::Transport => "transport",
            Self::Disconnected => "disconnected",
            Self::Timeout => "timeout",
            Self::Internal => "internal",
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
