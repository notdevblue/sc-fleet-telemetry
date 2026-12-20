//! WebSocket binary read and write helpers.

use std::net::TcpStream;

use shared_error::{Error, Result};
use tungstenite::{Error as WsError, Message, WebSocket};

pub type LiveSocket = WebSocket<TcpStream>;

pub fn read_binary(ws: &mut LiveSocket) -> Result<Vec<u8>> {
    loop {
        match ws.read() {
            Ok(Message::Binary(bytes)) => return Ok(bytes),
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| Error::transport("pong").with_source(err))?;
            }
            Ok(Message::Close(_)) => return Err(Error::disconnected("closed before hello")),
            Ok(_) => {}
            Err(err) => return Err(Error::transport(err.to_string()).with_source(err)),
        }
    }
}

pub fn send_binary(ws: &mut LiveSocket, bytes: &[u8]) -> Result<()> {
    ws.send(Message::Binary(bytes.to_vec()))
        .map_err(|err| Error::transport("send").with_source(err))
}

pub fn is_idle_read(err: &WsError) -> bool {
    matches!(
        err,
        WsError::Io(io)
            if io.kind() == std::io::ErrorKind::WouldBlock
                || io.kind() == std::io::ErrorKind::TimedOut
    )
}
