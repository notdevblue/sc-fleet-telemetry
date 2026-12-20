//! Typed listener failures. Cause types are preserved for logs and callers.

use server_core::EngineError;
use shared_auth::TicketError;
use shared_protocol::{ControlError, FrameError};

use crate::config::ConfigError;

/// Failures while binding, handshaking, or serving a live connection.
#[derive(Debug, thiserror::Error)]
pub enum ListenError {
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error(transparent)]
    Control(#[from] ControlError),
    #[error(transparent)]
    Ticket(#[from] TicketError),
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    WebSocket(#[from] tungstenite::Error),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("engine lock poisoned")]
    EngineLock,
    #[error("connection lock poisoned")]
    ConnLock,
    #[error("jti lock poisoned")]
    JtiLock,
    #[error("connection id lock poisoned")]
    ConnIdLock,
    #[error("ticket jti already used")]
    JtiAlreadyUsed,
    #[error("ticket room does not match Hello")]
    TicketRoomMismatch,
    #[error("ticket schema does not match Hello")]
    TicketSchemaMismatch,
    #[error("ticket role does not allow this client kind")]
    TicketRoleDenied,
    #[error("first frame must be Hello")]
    FirstFrameMustBeHello,
    #[error("closed before hello")]
    ClosedBeforeHello,
    #[error("websocket handshake interrupted")]
    HandshakeInterrupted,
    #[error("unknown message kind")]
    UnknownMessageKind,
    #[error("reauth payload mismatch")]
    ReauthPayloadMismatch,
    #[error("reauth room mismatch")]
    ReauthRoomMismatch,
    #[error("viewer cannot publish")]
    ViewerCannotPublish,
    #[error("publish frame missing privacy flag")]
    MissingPrivacyFlag,
}
