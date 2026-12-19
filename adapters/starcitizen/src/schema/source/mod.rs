//! Official proto locations inside the pinned SDK submodule.

/// Official SDK submodule root relative to the workspace.
pub const SDK_ROOT: &str = "third_party/starcitizen-sdk";

/// Official proto root inside the pinned SDK submodule.
pub const PROTO_ROOT: &str = "third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto";

/// Relative paths of the official schema files in the pinned SDK submodule.
pub const API_PROTO: &str =
    "third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/api.proto";
pub const TYPES_PROTO: &str =
    "third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/types.proto";
