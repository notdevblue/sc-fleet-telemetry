//! WebSocket binary read and write helpers.

use std::net::TcpStream;

use tungstenite::{Error as WsError, Message, WebSocket};

pub type LiveSocket = WebSocket<TcpStream>;

pub fn read_binary(ws: &mut LiveSocket) -> Result<Vec<u8>, String> {
    loop {
        match ws.read() {
            Ok(Message::Binary(bytes)) => return Ok(bytes),
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| format!("pong: {err}"))?;
            }
            Ok(Message::Close(_)) => return Err("closed before hello".into()),
            Ok(_) => {}
            Err(err) => return Err(err.to_string()),
        }
    }
}

pub fn send_binary(ws: &mut LiveSocket, bytes: &[u8]) -> Result<(), String> {
    ws.send(Message::Binary(bytes.to_vec()))
        .map_err(|err| format!("send: {err}"))
}

pub fn is_idle_read(err: &WsError) -> bool {
    matches!(
        err,
        WsError::Io(io)
            if io.kind() == std::io::ErrorKind::WouldBlock
                || io.kind() == std::io::ErrorKind::TimedOut
    )
}
