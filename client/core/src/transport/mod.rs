//! Transport pipeline that wires collect → normalize → filter → uplink.

use shared_protocol::{
    Channel, ClientKind, Envelope, Flags, HelloPayload, MessageKind, PROTOCOL_VERSION,
};
use shared_types::SlotId;

use crate::collect::{CollectError, Collector};
use crate::filter::Filter;
use crate::normalize::Normalizer;

/// Pipeline failures at the client foundation boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineError {
    Collect(CollectError),
}

/// Client-side processing pipeline. Adapters supply the concrete stages.
pub struct Pipeline<C, N, F> {
    pub collector: C,
    pub normalizer: N,
    pub filter: F,
}

impl<C, N, F> Pipeline<C, N, F>
where
    C: Collector,
    N: Normalizer<Input = crate::collect::RawFrame>,
    F: Filter<Payload = N::Output>,
{
    pub fn new(collector: C, normalizer: N, filter: F) -> Self {
        Self {
            collector,
            normalizer,
            filter,
        }
    }

    pub fn protocol_version(&self) -> u8 {
        PROTOCOL_VERSION
    }

    pub fn step(&mut self) -> Result<N::Output, PipelineError> {
        let raw = self.collector.collect().map_err(PipelineError::Collect)?;
        let mut output = self.normalizer.normalize(&raw);
        self.filter.apply(&mut output);
        Ok(output)
    }
}

/// Encode a Hello envelope for the first uplink frame.
pub fn encode_hello(hello: &HelloPayload) -> Result<Vec<u8>, String> {
    let payload = hello
        .encode()
        .map_err(|err| format!("hello payload: {err:?}"))?;
    Envelope::from_parts(
        MessageKind::Hello,
        Channel::Hello,
        SlotId::UNASSIGNED,
        1,
        Flags::empty(),
        payload,
    )
    .encode()
    .map_err(|err| format!("hello envelope: {err:?}"))
}

/// Encode a privacy-applied summary uplink frame.
pub fn encode_summary(slot: SlotId, seq: u32, payload: Vec<u8>) -> Result<Vec<u8>, String> {
    Envelope::from_parts(
        MessageKind::PubSummary,
        Channel::Summary,
        slot,
        seq,
        Flags::empty().with(Flags::PRIVACY_APPLIED),
        payload,
    )
    .encode()
    .map_err(|err| format!("summary envelope: {err:?}"))
}

/// Decode one inbound envelope.
pub fn decode_frame(bytes: &[u8]) -> Result<Envelope, String> {
    Envelope::decode(bytes).map_err(|err| format!("envelope: {err:?}"))
}

/// Map a ticket role to the Hello client kind used on the wire.
pub fn client_kind_for_publisher(publisher: bool) -> ClientKind {
    if publisher {
        ClientKind::Publisher
    } else {
        ClientKind::Viewer
    }
}
