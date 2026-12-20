//! Transport pipeline that wires collect → normalize → filter → uplink.

mod error;
mod pipeline;

pub use error::PipelineError;
pub use pipeline::Pipeline;
