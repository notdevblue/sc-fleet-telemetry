//! Control-plane message stubs. Encoding is left for a later phase.

mod demand;
mod hello;
mod message;
mod session;

pub use demand::{DetailDemand, DetailSubscribe, DetailUnsubscribe};
pub use hello::{ClientKind, HelloPayload, ReauthPayload};
pub use message::ControlMessage;
pub use session::{ErrorCode, Kick, PresenceState};
