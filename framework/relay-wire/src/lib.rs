//! Domain-agnostic wire protocol for a dump relay.
//!
//! This crate knows nothing about Star Citizen. Protocol version, magic bytes,
//! channels, message kinds, flags, and payload ceilings are defined only here.
//! The relay inspects the 24-byte envelope header; inner payloads stay opaque.
//!
//! Internal layout:
//! - `frame`: envelope header, channel, kind, flags
//! - `control`: hello / demand / session control messages
//! - `ticket`: claims, roles, verify contract

#![forbid(unsafe_code)]

pub mod control;
pub mod frame;
pub mod ticket;

pub use control::{
    ClientKind, ControlMessage, DetailDemand, DetailSubscribe, DetailUnsubscribe, ErrorCode,
    HelloPayload, Kick, PresenceState, ReauthPayload,
};
pub use frame::{
    Channel, EnvelopeHeader, Flags, MessageKind, HEADER_LEN, MAGIC, MAX_DETAIL_PAYLOAD,
    MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD, MAX_SUMMARY_PAYLOAD, PROTOCOL_VERSION,
};
pub use ticket::{
    TicketClaims, TicketError, TicketRole, TicketVerifier, TICKET_TTL_SECS, TICKET_VERSION,
};
