//! Structured client configuration. Endpoint default comes from the adapter.

/// Client runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub mock: bool,
    pub endpoint: String,
    pub schema_tag: &'static str,
    pub stream_hz: u32,
    pub live_endpoint: String,
    pub client_version: String,
}
