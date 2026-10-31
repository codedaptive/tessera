//! How a proxy serving in-process keeps trying the server.

use std::time::Duration;

/// The backoff of a proxy that lost (or never found) the server, as the fork's: the first try after `base`,
/// each next one after twice the last, never longer than `max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DaemonRetry {
    pub base: Duration,
    pub max: Duration,
}
