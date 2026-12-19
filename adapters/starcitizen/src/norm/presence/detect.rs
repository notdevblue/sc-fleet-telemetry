//! proto3 presence: missing submessages, missing optionals, unspecified enums.

use crate::schema::identity::SchemaPin;

/// Whether a decoded field is an actual value or was not provided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldPresence {
    Present,
    Absent,
    /// proto3 default (`0` / `false` / empty) that Phase 0 still has to classify.
    AmbiguousDefault,
}

/// Map of field path → presence for one telemetry frame.
pub trait PresenceMap {
    fn presence(&self, field_path: &str) -> FieldPresence;
}

/// Builds a presence map from a decoded frame.
pub trait PresenceDetector {
    type Frame;
    type Map: PresenceMap;

    fn schema(&self) -> SchemaPin {
        SchemaPin::SC_5_0_4
    }

    fn detect(&self, frame: &Self::Frame) -> Self::Map;
}

/// Empty placeholder map used by the crate skeleton.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmptyPresenceMap;

impl PresenceMap for EmptyPresenceMap {
    fn presence(&self, _field_path: &str) -> FieldPresence {
        FieldPresence::Absent
    }
}
