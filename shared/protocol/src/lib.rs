//! Shared wire protocol for the server and client foundations.
//!
//! This crate knows nothing about game-specific payload fields. Protocol
//! version, magic bytes, channels, message kinds, flags, payload ceilings,
//! the live WebSocket path, and control messages are defined only here.
//! Identifiers and presence state come from `shared-types`. Codec failures
//! use `shared-error`.
//!
//! Internal layout:
//! - `frame`: envelope header, channel, kind, flags, encode/decode
//! - `control`: hello / reauth / presence / demand / session messages
//! - `wire`: little-endian helpers used by control codecs

#![forbid(unsafe_code)]

/// Live WebSocket endpoint path. Server accept and later client connect both use this.
pub const LIVE_WS_PATH: &str = "/live";

pub mod control;
pub mod frame;
mod wire;

pub use control::{
    control_kind, decode_control, decode_demand, decode_subscribe, decode_unsubscribe,
    encode_control, encode_demand, encode_subscribe, encode_unsubscribe, ClientKind,
    ControlMessage, DetailDemand, DetailSubscribe, DetailUnsubscribe, ErrorCode, HelloPayload,
    Kick, ReauthPayload, SummaryPayload,
};
pub use frame::{
    crc32c, decode_envelope, decode_header, encode_envelope, encode_header, max_payload_for,
    Channel, Envelope, EnvelopeHeader, Flags, MessageKind, CRC_OFFSET, HEADER_LEN, MAGIC,
    MAX_CONTROL_PAYLOAD, MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD,
    MAX_SUMMARY_PAYLOAD, PROTOCOL_VERSION,
};
