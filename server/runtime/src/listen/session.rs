//! Per-connection session: Hello join, outbound drain, uplink, reauth, and leave.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

use shared_error::{Error, Result};
use shared_protocol::{decode_control, decode_envelope, ControlMessage, MessageKind};
use shared_types::PresenceState;

use super::frames::heartbeat_frame;
use super::handshake::{accept_hello, admit_ticket, upgrade, Joined};
use super::hub::{broadcast, leave_room, publish, send_join_snapshot, ConnHandle, Hub};
use super::io::{close_socket, read_socket, send_binary, LiveSocket, SocketRead};

pub fn handle_connection(
    stream: std::net::TcpStream,
    hub: Arc<Hub>,
    shutdown: Arc<AtomicBool>,
) -> Result<()> {
    stream.set_read_timeout(Some(hub.hello_timeout))?;
    let _ = stream.set_nodelay(true);
    let mut ws = upgrade(stream)?;
    let joined = accept_hello(&mut ws, &hub)?;
    run_session(&mut ws, hub, joined, shutdown)
}

/// Connection-local outbound sequence. Starts at 0; the first frame uses 1.
pub fn next_seq(seq: &mut u32) -> u32 {
    *seq = seq.saturating_add(1);
    *seq
}

fn run_session(
    ws: &mut LiveSocket,
    hub: Arc<Hub>,
    joined: Joined,
    shutdown: Arc<AtomicBool>,
) -> Result<()> {
    let mut conn_id = 0;
    let mut seq = 0;
    let result = match setup_session(ws, &hub, &joined, &mut conn_id, &mut seq) {
        Ok(rx) => match ws
            .get_mut()
            .set_read_timeout(Some(hub.session_read_timeout))
        {
            Ok(()) => connection_loop(ws, &rx, &hub, &joined, &shutdown, &mut seq),
            Err(err) => Err(err.into()),
        },
        Err(err) => Err(err),
    };
    leave_room(&hub, &joined.room_id, joined.slot, conn_id, &mut seq);
    close_socket(ws);
    result
}

fn setup_session(
    ws: &mut LiveSocket,
    hub: &Hub,
    joined: &Joined,
    conn_id: &mut u64,
    seq: &mut u32,
) -> Result<Receiver<Vec<u8>>> {
    let (tx, rx) = mpsc::channel();
    *conn_id = hub.next_id()?;
    {
        let mut connections = hub
            .connections
            .lock()
            .map_err(|_| Error::internal("conn lock"))?;
        connections.push(ConnHandle {
            id: *conn_id,
            room_id: joined.room_id.clone(),
            slot: joined.slot,
            outbound: tx,
        });
    }

    println!(
        "join room={} slot={} kind={:?}",
        joined.room_id.as_str(),
        joined.slot.raw(),
        joined.client_kind
    );

    send_join_snapshot(ws, hub, &joined.room_id, joined.slot, seq)?;
    let live = super::frames::presence_frame(joined.slot, PresenceState::Live, *seq)?;
    let _ = broadcast(hub, &joined.room_id, joined.slot, &live, false);
    Ok(rx)
}

fn connection_loop(
    ws: &mut LiveSocket,
    rx: &Receiver<Vec<u8>>,
    hub: &Hub,
    joined: &Joined,
    shutdown: &AtomicBool,
    seq: &mut u32,
) -> Result<()> {
    while !shutdown.load(Ordering::SeqCst) {
        while let Ok(frame) = rx.try_recv() {
            send_binary(ws, &frame)?;
        }
        match read_socket(ws)? {
            SocketRead::Binary(bytes) => {
                handle_uplink(ws, hub, joined, &bytes, seq)?;
            }
            SocketRead::Idle => {}
            SocketRead::Closed => break,
        }
    }
    Ok(())
}

fn handle_uplink(
    ws: &mut LiveSocket,
    hub: &Hub,
    joined: &Joined,
    bytes: &[u8],
    seq: &mut u32,
) -> Result<()> {
    let envelope = decode_envelope(bytes)?;
    match envelope.header.kind() {
        Some(MessageKind::Heartbeat) => {
            send_binary(ws, &heartbeat_frame(joined.slot, next_seq(seq))?)
        }
        Some(MessageKind::Reauth) => handle_reauth(hub, joined, &envelope.payload),
        Some(kind) if is_publish_kind(kind) => publish(
            hub,
            &joined.room_id,
            joined.slot,
            joined.client_kind,
            envelope,
            seq,
        ),
        Some(other) => {
            eprintln!(
                "server-runtime: ignoring kind {other:?} from slot {}",
                joined.slot.raw()
            );
            Ok(())
        }
        None => Err(Error::protocol("unknown message kind")),
    }
}

fn is_publish_kind(kind: MessageKind) -> bool {
    matches!(
        kind,
        MessageKind::PubSummary
            | MessageKind::PubEvent
            | MessageKind::PubDetail
            | MessageKind::PubKeyframe
    )
}

fn handle_reauth(hub: &Hub, joined: &Joined, payload: &[u8]) -> Result<()> {
    let ticket = match decode_control(MessageKind::Reauth, payload)? {
        ControlMessage::Reauth(payload) => payload.ticket,
        _ => return Err(Error::protocol("reauth payload mismatch")),
    };
    admit_ticket(
        hub,
        &ticket,
        &joined.schema_tag,
        &joined.room_id,
        joined.client_kind,
    )?;
    Ok(())
}
