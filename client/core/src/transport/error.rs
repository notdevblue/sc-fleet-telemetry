//! Pipeline failures at the client foundation boundary.

use crate::collect::CollectError;

/// Pipeline failures at the client foundation boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PipelineError {
    #[error(transparent)]
    Collect(#[from] CollectError),
}
