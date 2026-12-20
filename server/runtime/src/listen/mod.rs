//! WebSocket listener wiring. Bind, handshake, session, and fan-out stay in sibling files.

mod auth;
mod broadcast;
mod clock;
mod connection;
mod frames;
mod handshake;
mod hub;
mod io;
mod leave;
mod publish;
mod server;
mod session;
mod snapshot;
mod uplink;

pub use server::serve;
