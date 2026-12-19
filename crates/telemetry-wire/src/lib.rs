//! Wire protocol types for the live fleet broadcast.
//!
//! The relay inspects only the 24-byte envelope header. Inner payloads stay
//! opaque bytes. This crate is the only shared dependency of `live-relay`.

#![forbid(unsafe_code)]

pub mod channel;
pub mod control;
pub mod envelope;
pub mod flags;
pub mod kind;
pub mod ticket;

pub use channel::Channel;
pub use control::{
    ClientKind, ControlMessage, DetailDemand, DetailSubscribe, DetailUnsubscribe, ErrorCode,
    HelloPayload, Kick, PresenceState, ReauthPayload,
};
pub use envelope::{
    EnvelopeHeader, HEADER_LEN, MAGIC, MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD,
    MAX_SUMMARY_PAYLOAD, PROTOCOL_VERSION,
};
pub use flags::Flags;
pub use kind::MessageKind;
pub use ticket::{TicketClaims, TicketRole, TICKET_TTL_SECS, TICKET_VERSION};

/// Schema tag carried in Hello and ticket claim `sch`.
pub const SCHEMA_TAG: &str = "sc-5.0.4";

/// Official telemetry protobuf package allowed by tickets.
pub const SCHEMA_PACKAGE: &str = "sc.game.telemetry.v1";
