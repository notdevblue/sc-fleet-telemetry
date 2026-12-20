//! Transport pipeline that wires collect → normalize → filter → uplink.

use shared_protocol::PROTOCOL_VERSION;

use super::error::PipelineError;
use crate::collect::Collector;
use crate::filter::Filter;
use crate::normalize::Normalizer;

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
        let raw = self.collector.collect()?;
        let mut output = self.normalizer.normalize(&raw);
        self.filter.apply(&mut output);
        Ok(output)
    }
}
