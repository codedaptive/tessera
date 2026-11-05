//! Process-wide default measurement bound, stored in nanoseconds.

use std::sync::atomic::AtomicU64;
use std::time::Duration;

/// The fork's `MEASURE_TIMEOUT_MS` (`src/mcp/index-freshness.ts`): its change count may fall back to a full scan of
/// a huge tree, and a status answer must not wait on it.
const MEASURE_TIMEOUT: Duration = Duration::from_millis(8_000);

pub(super) static DEFAULT_MEASUREMENT_TIMEOUT: AtomicU64 = AtomicU64::new(MEASURE_TIMEOUT.as_nanos() as u64);
