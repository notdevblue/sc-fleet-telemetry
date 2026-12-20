//! Synthetic summary bytes for the local mock source. Not a live schema decode.

/// Opaque mock summary used when the game process is absent.
pub fn mock_summary_bytes(seq: u32) -> Vec<u8> {
    format!("sc-mock-summary:{seq}").into_bytes()
}
