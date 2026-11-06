//! `StopGrace`: what one effective `BuilderService::stop` gave, as `stop_grace_record` keeps it in tests.

use std::time::Duration;

/// One effective stop's observed bounds.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StopGrace {
    /// The grace the caller gave the running job.
    pub(crate) grace: Duration,
    /// The timeout passed to the hold teardown wait, at most `HOLD_TEARDOWN`.
    pub(crate) teardown_wait: Duration,
}
