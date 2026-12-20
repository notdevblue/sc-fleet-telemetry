//! Local demo defaults. Bind, room, and ticket identity live only here.

/// Ephemeral loopback bind so the demo does not collide with a running server.
pub const DEMO_BIND: &str = "127.0.0.1:0";
/// Local-only ticket secret used to sign demo tickets.
pub const DEMO_TICKET_SECRET: &str = "local-demo-ticket-secret";
/// Room opened for the publisher and subscriber.
pub const DEMO_ROOM_ID: &str = "local-demo-room";
/// Publisher member id.
pub const DEMO_PUB_MID: &str = "demo-publisher";
/// Subscriber member id.
pub const DEMO_SUB_MID: &str = "demo-subscriber";
/// Publisher callsign shown in room metadata.
pub const DEMO_PUB_CS: &str = "demo-pub";
/// Subscriber callsign shown in room metadata.
pub const DEMO_SUB_CS: &str = "demo-sub";
/// How long to wait for the listener ready signal.
pub const DEMO_READY_WAIT_MS: u64 = 3_000;
/// Publisher ticket nonce. Each Hello needs a fresh `jti`.
pub const DEMO_PUB_JTI: &str = "demo-pub-jti";
/// Subscriber ticket nonce. Each Hello needs a fresh `jti`.
pub const DEMO_SUB_JTI: &str = "demo-sub-jti";
