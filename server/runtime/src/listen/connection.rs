//! Per-connection session loop: decode frames, drain outbound, handle leave.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Duration;

use super::broadcast::broadcast;
use super::handshake::{accept_hello, upgrade, Joined};
use super::hub::{ConnHandle, Hub};
use super::io::LiveSocket;
use super::leave::leave_room;
use super::session::connection_loop;
use super::snapshot::send_join_snapshot;

pub fn handle_connection(
    stream: std::net::TcpStream,
    hub: Arc<Hub>,
    shutdown: Arc<AtomicBool>,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(hub.hello_timeout))
        .map_err(|err| format!("hello timeout: {err}"))?;
    let _ = stream.set_nodelay(true);
    let mut ws = upgrade(stream)?;
    let joined = accept_hello(&mut ws, &hub)?;
    run_session(&mut ws, hub, joined, shutdown)
}

fn run_session(
    ws: &mut LiveSocket,
    hub: Arc<Hub>,
    joined: Joined,
    shutdown: Arc<AtomicBool>,
) -> Result<(), String> {
    let mut conn_id = 0;
    let mut seq = 1;
    let result = match setup_session(ws, &hub, &joined, &mut conn_id) {
        Ok((rx, start_seq)) => {
            seq = start_seq;
            match ws
                .get_mut()
                .set_read_timeout(Some(Duration::from_millis(50)))
            {
                Ok(()) => connection_loop(ws, &rx, &hub, &joined, &shutdown, &mut seq),
                Err(err) => Err(format!("read timeout: {err}")),
            }
        }
        Err(err) => Err(err),
    };
    leave_room(&hub, &joined, conn_id, seq);
    let _ = ws.close(None);
    result
}

fn setup_session(
    ws: &mut LiveSocket,
    hub: &Hub,
    joined: &Joined,
    conn_id: &mut u64,
) -> Result<(Receiver<Vec<u8>>, u32), String> {
    let (tx, rx) = mpsc::channel();
    *conn_id = hub.next_id()?;
    {
        let mut connections = hub.connections.lock().map_err(|_| "conn lock")?;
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

    let seq = send_join_snapshot(ws, hub, &joined.room_id, joined.slot)?;
    let live = super::frames::presence_frame(joined.slot, shared_types::PresenceState::Live, seq)?;
    let _ = broadcast(hub, &joined.room_id, joined.slot, &live, false);
    Ok((rx, seq))
}
