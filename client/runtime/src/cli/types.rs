//! Parsed client command line.

/// Parsed client command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub mock: bool,
    pub endpoint: Option<String>,
}
