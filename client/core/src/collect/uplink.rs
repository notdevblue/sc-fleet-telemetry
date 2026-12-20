//! Domain-neutral uplink sample produced by a telemetry source.

use shared_protocol::{Channel, MessageKind};

/// One already-filtered sample ready for envelope conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UplinkSample {
    pub kind: MessageKind,
    pub channel: Channel,
    pub payload: Vec<u8>,
    pub privacy_applied: bool,
}
