//! Fixed envelope header and the fields that live inside it.

mod channel;
mod codec;
mod envelope;
mod flags;
mod kind;

pub use channel::Channel;
pub use codec::{Envelope, FrameError};
pub use envelope::{
    EnvelopeHeader, HEADER_LEN, MAGIC, MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD,
    MAX_SUMMARY_PAYLOAD, PROTOCOL_VERSION,
};
pub use flags::Flags;
pub use kind::MessageKind;
