//! Local demo orchestration: server, tickets, and client sessions.

mod clock;
mod demo;
mod server;
mod target;
mod tickets;

pub use demo::run_clients;
pub use server::start_server;
