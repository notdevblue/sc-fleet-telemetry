//! Domain frame and link types. No transport encoding lives here.

/// Whether the local game telemetry stream is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameLink {
    Up,
    Down,
}

/// Placeholder decoded frame until schema codegen lands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomainFrame {
    pub schema_tag: String,
    pub game_link: Option<GameLink>,
    pub bytes: Vec<u8>,
}
