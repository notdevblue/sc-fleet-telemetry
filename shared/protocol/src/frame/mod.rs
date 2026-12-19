mod channel;
mod crc;
mod decode;
mod encode;
mod envelope;
mod error;
mod flags;
mod kind;
mod limits;

pub use channel::Channel;
pub use crc::crc32c;
pub use decode::{decode_envelope, decode_header};
pub use encode::{encode_envelope, encode_header};
pub use envelope::{
    Envelope, EnvelopeHeader, CRC_OFFSET, HEADER_LEN, MAGIC, MAX_CONTROL_PAYLOAD,
    MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD, MAX_SUMMARY_PAYLOAD,
    PROTOCOL_VERSION,
};
pub use error::FrameError;
pub use flags::Flags;
pub use kind::MessageKind;
pub use limits::max_payload_for;
