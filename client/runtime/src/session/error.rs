//! Session failures at the client runtime boundary.

/// WebSocket session failures. Ticket bytes are never included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    Connect(String),
    Handshake(String),
    Io(String),
    Protocol(String),
    Closed,
    Timeout,
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connect(msg) => write!(f, "connect: {msg}"),
            Self::Handshake(msg) => write!(f, "handshake: {msg}"),
            Self::Io(msg) => write!(f, "io: {msg}"),
            Self::Protocol(msg) => write!(f, "protocol: {msg}"),
            Self::Closed => write!(f, "session closed"),
            Self::Timeout => write!(f, "session timeout"),
        }
    }
}
