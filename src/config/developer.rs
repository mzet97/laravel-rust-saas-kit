//! Installation rate limits and the optional local webhook receiver.
use laravel::config::Section;

/// Optional callbacks are restricted to one explicitly configured local receiver.
#[derive(Debug, Clone, Section)]
pub struct Developer {
    /// Exact opt-in loopback endpoint for development tests.
    #[env("DEVELOPER_LOCAL_WEBHOOK")]
    pub local_webhook: Option<String>,
    /// Fixed-window request budget per installation.
    #[env("DEVELOPER_REQUESTS_PER_MINUTE", default = 60)]
    pub requests_per_minute: i64,
}
