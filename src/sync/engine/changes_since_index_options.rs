//! `ChangesSinceIndexOptions`: how `changes_since_index` counts, and for how long.

use std::time::{Duration, Instant};

use crate::extract::ScanConfig;

/// Settings used when `changes_since_index` starts a new pending measurement. Calls joining the same lexically
/// resolved root inherit the first pending call's scan, index path, timeout and clock; their own options are ignored.
/// `ChangesSinceIndexOptions::default()` uses zero-config discovery, an 8 second bound and the system clock.
pub struct ChangesSinceIndexOptions<'a> {
    /// The project's discovery settings, as the build and sync of the same index use them. Status uses these
    /// full-scan candidates, skipping discovered files that cannot be read even if they have since disappeared.
    pub scan: ScanConfig,
    /// The first pending caller's wait budget (the fork's `MEASURE_TIMEOUT_MS`), measured by the greater of elapsed
    /// `clock` time and wall time. At expiry all sharers answer unknown; the worker stops at its next checkpoint.
    /// A join is looked up before zero-budget or worker-cap rejection, so a joiner's budget does not bound its wait.
    pub timeout: Duration,
    /// An injectable deadline clock, sampled only on the first pending caller's thread; joiners' clocks are not
    /// sampled. Wall time also bounds the owner's wait.
    pub clock: &'a (dyn Fn() -> Instant + Sync),
}
