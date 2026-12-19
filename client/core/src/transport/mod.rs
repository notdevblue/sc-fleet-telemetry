//! Transport pipeline that wires collect → normalize → filter → uplink.

use shared_protocol::PROTOCOL_VERSION;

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
