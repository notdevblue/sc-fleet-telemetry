//! WebSocket listener wiring. Bind, handshake, session, hub, I/O, and frames stay in sibling files.

mod frames;
mod handshake;
mod hub;
mod io;
mod server;
mod session;

pub use server::serve;
