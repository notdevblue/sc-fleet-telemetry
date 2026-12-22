//! Filter trait applied before uplink.

/// Removes fields the local share policy does not allow.
pub trait Filter {
    type Payload;

    fn apply(&self, payload: &mut Self::Payload);
}
