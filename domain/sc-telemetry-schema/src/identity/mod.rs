//! Schema tag and protobuf package pin. Single source of truth for identifiers.

/// SDK / schema pin used by Hello and tickets.
pub const SCHEMA_TAG: &str = "sc-5.0.4";

/// Protobuf package name for this pin.
pub const PROTO_PACKAGE: &str = "sc.game.telemetry.v1";

/// Game version named by the official SDK tag.
pub const GAME_VERSION: &str = "Star Citizen Alpha 5.0.0";

/// Placeholder until prost/tonic generation is wired in a later phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaPin {
    pub tag: &'static str,
    pub package: &'static str,
}

impl SchemaPin {
    pub const SC_5_0_4: Self = Self {
        tag: SCHEMA_TAG,
        package: PROTO_PACKAGE,
    };
}

impl Default for SchemaPin {
    fn default() -> Self {
        Self::SC_5_0_4
    }
}
