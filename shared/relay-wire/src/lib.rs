//! Shared wire protocol for the fleet relay and local agent.
//!
//! This crate knows nothing about Star Citizen gameplay fields. Protocol
//! version, magic bytes, channels, message kinds, flags, payload ceilings,
//! slot/room identifiers, presence, demand messages, and ticket contracts
//! are defined only here.
//!
//! Internal layout:
//! - `identity`: RoomId, SlotId
//! - `frame`: envelope header, channel, kind, flags
//! - `control`: hello / demand / session control messages
//! - `ticket`: claims, roles, verify contract

#![forbid(unsafe_code)]

pub mod control;
pub mod frame;
pub mod identity;
pub mod ticket;

pub use control::{
    ClientKind, ControlMessage, DetailDemand, DetailSubscribe, DetailUnsubscribe, ErrorCode,
    HelloPayload, Kick, PresenceState, ReauthPayload,
};
pub use frame::{
    Channel, EnvelopeHeader, Flags, MessageKind, HEADER_LEN, MAGIC, MAX_DETAIL_PAYLOAD,
    MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD, MAX_SUMMARY_PAYLOAD, PROTOCOL_VERSION,
};
pub use identity::{RoomId, SlotId};
pub use ticket::{
    TicketClaims, TicketError, TicketRole, TicketVerifier, TICKET_TTL_SECS, TICKET_VERSION,
};
