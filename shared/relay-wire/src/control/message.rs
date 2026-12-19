//! Tagged control message used by later codec work.

use super::demand::{DetailDemand, DetailSubscribe, DetailUnsubscribe};
use super::hello::{HelloPayload, ReauthPayload};
use super::session::{ErrorCode, Kick, PresenceState};
use crate::identity::SlotId;

/// Tagged control message used by later codec work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlMessage {
    Hello(HelloPayload),
    Reauth(ReauthPayload),
    Heartbeat,
    DetailSubscribe(DetailSubscribe),
    DetailUnsubscribe(DetailUnsubscribe),
    DetailDemand(DetailDemand),
    Kick(Kick),
    Error {
        code: ErrorCode,
    },
    Presence {
        member_slot: SlotId,
        state: PresenceState,
    },
}
