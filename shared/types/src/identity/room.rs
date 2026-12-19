//! Opaque room identifier issued by the auth ticket (`oid`).

/// Opaque room identifier issued by the auth ticket (`oid`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoomId(pub String);

impl RoomId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
