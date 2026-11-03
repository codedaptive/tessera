//! `ChangesSinceIndexOptions::default`: the fork's status probe settings.

use std::time::{Duration, Instant};

use super::changes_since_index_options::ChangesSinceIndexOptions;
use crate::extract::ScanConfig;

/// The fork's `MEASURE_TIMEOUT_MS` (`src/mcp/index-freshness.ts`): its change count may fall back to a full scan of
/// a huge tree, and a status answer must not wait on it.
const MEASURE_TIMEOUT: Duration = Duration::from_millis(8_000);

impl Default for ChangesSinceIndexOptions<'_> {
    fn default() -> Self {
        ChangesSinceIndexOptions { scan: ScanConfig::default(), timeout: MEASURE_TIMEOUT, clock: &Instant::now }
    }
}
