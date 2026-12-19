//! Opaque summary payload. The server copies these bytes as-is.

/// Summary payload stays opaque. Encode/decode copies the bytes unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryPayload {
    pub bytes: Vec<u8>,
}

impl SummaryPayload {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn encode(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    pub fn decode(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.to_vec(),
        }
    }
}
