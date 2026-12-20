//! WebSocket stream type used by the client session.

use std::net::TcpStream;

use tungstenite::WebSocket;

/// Plain TCP WebSocket used for local and later TLS-terminated `/live`.
pub type ClientSocket = WebSocket<TcpStream>;
