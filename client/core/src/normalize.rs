//! Normalizer trait that turns a collected frame into a decoded model.

/// Decodes and normalizes one collected frame.
pub trait Normalizer {
    type Input;
    type Output;

    fn normalize(&self, input: &Self::Input) -> Self::Output;
}
