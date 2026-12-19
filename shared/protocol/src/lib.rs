//! Shared wire protocol for the server and client foundations.
//!
//! This crate knows nothing about game-specific payload fields. Protocol
//! version, magic bytes, channels, message kinds, flags, payload ceilings,
//! and control messages are defined only here. Identifiers and presence
//! state come from `shared-types`.
//!
//! Internal layout:
//! - `frame`: envelope header, channel, kind, flags, encode/decode
//! - `control`: hello / presence / summary / demand / session messages

#![forbid(unsafe_code)]

pub mod control;
pub mod frame;

pub use control::{
    ClientKind, CodecError, ControlMessage, DetailDemand, DetailSubscribe, DetailUnsubscribe,
    ErrorCode, HelloPayload, Kick, PresencePayload, ReauthPayload, SummaryPayload,
};
pub use frame::{
    Channel, Envelope, EnvelopeHeader, Flags, FrameError, MessageKind, HEADER_LEN, MAGIC,
    MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD, MAX_SUMMARY_PAYLOAD,
    PROTOCOL_VERSION,
};
