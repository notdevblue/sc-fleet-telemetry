//! Read loop for an admitted WebSocket session.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;

use shared_error::{Error, Result};
use tungstenite::{Error as WsError, Message};

use super::handshake::Joined;
use super::hub::Hub;
use super::io::{is_idle_read, send_binary, LiveSocket};
use super::uplink::handle_uplink;

pub fn connection_loop(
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
        match ws.read() {
            Ok(Message::Binary(bytes)) => {
                handle_uplink(
                    ws,
                    hub,
                    &joined.room_id,
                    joined.slot,
                    joined.client_kind,
                    &joined.schema_tag,
                    &bytes,
                    seq,
                )?;
            }
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| Error::transport("pong").with_source(err))?;
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(err) if is_idle_read(&err) => {}
            Err(WsError::ConnectionClosed) | Err(WsError::AlreadyClosed) => break,
            Err(WsError::Io(io))
                if matches!(
                    io.kind(),
                    std::io::ErrorKind::ConnectionReset
                        | std::io::ErrorKind::BrokenPipe
                        | std::io::ErrorKind::UnexpectedEof
                ) =>
            {
                break;
            }
            Err(WsError::Protocol(_)) => break,
            Err(err) => return Err(Error::transport("read").with_source(err)),
        }
    }
    Ok(())
}
