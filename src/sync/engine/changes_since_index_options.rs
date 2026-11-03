//! `ChangesSinceIndexOptions`: how `changes_since_index` counts, and for how long.

use std::time::{Duration, Instant};

use crate::extract::ScanConfig;

/// The settings of one `changes_since_index` count. `ChangesSinceIndexOptions::default()` is the fork's status
/// probe: zero-config discovery, an 8 second bound, the system clock.
pub struct ChangesSinceIndexOptions<'a> {
    /// The project's discovery settings, as the build and sync of the same index use them. Status uses these
    /// full-scan candidates, skipping discovered files that cannot be read even if they have since disappeared.
    pub scan: ScanConfig,
    /// The caller's wait budget (the fork's `MEASURE_TIMEOUT_MS`), measured by the greater of elapsed `clock`
    /// time and wall time. At expiry the caller answers unknown; the worker stops at its next checkpoint.
    pub timeout: Duration,
    /// An injectable deadline clock, sampled on the caller thread; wall time also bounds the wait.
    pub clock: &'a (dyn Fn() -> Instant + Sync),
}
