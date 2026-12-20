//! Send current live summaries to a newly joined connection.

use shared_error::{Error, Result};
use shared_protocol::Flags;
use shared_types::PresenceState;

use super::frames::{presence_frame, summary_frame};
use super::hub::Hub;
use super::io::{send_binary, LiveSocket};

pub fn send_join_snapshot(
    ws: &mut LiveSocket,
    hub: &Hub,
    room_id: &shared_types::RoomId,
    slot: shared_types::SlotId,
) -> Result<u32> {
    let snapshot = {
        let engine = hub
            .engine
            .lock()
            .map_err(|_| Error::internal("engine lock"))?;
        engine.snapshot(room_id)?
    };

    let mut seq = 1u32;
    let live = presence_frame(slot, PresenceState::Live, seq)?;
    send_binary(ws, &live)?;

    for member in snapshot.slots {
        seq = seq.saturating_add(1);
        let presence = presence_frame(member.slot, member.state, seq)?;
        send_binary(ws, &presence)?;
        if !member.summary.is_empty() {
            seq = seq.saturating_add(1);
            let flags = Flags::empty().with(Flags::PRIVACY_APPLIED);
            let summary = summary_frame(member.slot, seq, member.summary, flags)?;
            send_binary(ws, &summary)?;
        }
    }
    Ok(seq)
}
