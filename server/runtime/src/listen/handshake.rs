//! WebSocket upgrade, Hello decode, and HMAC ticket verification.

use std::net::TcpStream;
use std::sync::Arc;

use shared_auth::TicketVerifier;
use shared_protocol::{decode_control, decode_envelope, ClientKind, ControlMessage, MessageKind};
use shared_types::{RoomId, SlotId};

use super::auth::hello_matches_ticket;
use super::clock::unix_now;
use super::hub::Hub;
use super::io::{read_binary, LiveSocket};

pub struct Joined {
    pub room_id: RoomId,
    pub slot: SlotId,
    pub client_kind: ClientKind,
    pub schema_tag: String,
}

pub fn upgrade(stream: TcpStream) -> Result<LiveSocket, String> {
    tungstenite::accept(stream).map_err(|err| format!("websocket handshake: {err}"))
}

pub fn accept_hello(ws: &mut LiveSocket, hub: &Arc<Hub>) -> Result<Joined, String> {
    let hello_bytes = read_binary(ws).map_err(|err| format!("hello read: {err}"))?;
    let hello_frame =
        decode_envelope(&hello_bytes).map_err(|err| format!("hello envelope: {err:?}"))?;
    if hello_frame.header.kind() != Some(MessageKind::Hello) {
        return Err("first frame must be Hello".into());
    }
    let hello = match decode_control(MessageKind::Hello, &hello_frame.payload)
        .map_err(|err| format!("hello payload: {err:?}"))?
    {
        ControlMessage::Hello(payload) => payload,
        _ => return Err("first frame must be Hello".into()),
    };

    let claims = hub
        .verifier
        .verify(&hello.ticket, unix_now(), &hello.schema_tag)
        .map_err(|err| format!("ticket rejected: {err:?}"))?;
    hello_matches_ticket(&hello, &claims)?;
    hub.remember_jti(claims.jti.clone())?;

    let slot = {
        let mut engine = hub.engine.lock().map_err(|_| "engine lock")?;
        engine
            .admit_connection()
            .map_err(|err| format!("engine: {err:?}"))?;
        match engine.join(hello.room_id.clone(), claims.mid.clone(), claims.cs.clone()) {
            Ok(slot) => slot,
            Err(err) => {
                engine.release_connection();
                return Err(format!("engine: {err:?}"));
            }
        }
    };

    Ok(Joined {
        room_id: hello.room_id,
        slot,
        client_kind: hello.client_kind,
        schema_tag: hello.schema_tag,
    })
}
