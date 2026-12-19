//! Payload ceilings keyed by message kind. Values come from envelope constants.

use super::envelope::{
    MAX_CONTROL_PAYLOAD, MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD,
    MAX_SUMMARY_PAYLOAD,
};
use super::kind::MessageKind;

/// Maximum payload accepted for a message kind.
pub const fn max_payload_for(kind: MessageKind) -> u32 {
    match kind {
        MessageKind::Hello
        | MessageKind::Reauth
        | MessageKind::Heartbeat
        | MessageKind::DetailSubscribe
        | MessageKind::DetailUnsubscribe
        | MessageKind::DetailDemand
        | MessageKind::KickOrError
        | MessageKind::Presence => MAX_CONTROL_PAYLOAD,
        MessageKind::PubSummary => MAX_SUMMARY_PAYLOAD,
        MessageKind::PubEvent | MessageKind::RoomEvent => MAX_EVENT_PAYLOAD,
        MessageKind::PubDetail | MessageKind::PubKeyframe | MessageKind::DetailFrame => {
            MAX_DETAIL_PAYLOAD
        }
        MessageKind::RoomSnapshot | MessageKind::RoomTick => MAX_SNAPSHOT_PAYLOAD,
    }
}
