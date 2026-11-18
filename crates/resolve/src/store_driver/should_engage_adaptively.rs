//! `should_engage_adaptively`: whether a sequential run starts its pool part way.

/// Fewest references still to resolve for the run to start the pool part way (resolver-pool.ts:78
/// `ADAPTIVE_ENGAGE_MIN_REFS`): a rate measured on a busy machine inflates every projection, and a pool's start
/// costs more than a small remainder would take.
const ADAPTIVE_ENGAGE_MIN_REFS: usize = 20_000;

/// Projected sequential time left, in ms, from which the pool is worth starting (index.ts:2832
/// `ADAPTIVE_ENGAGE_SETTLE_MS`): it has to clear the fan-out's own overhead.
const ADAPTIVE_ENGAGE_SETTLE_MS: u128 = 400;

/// Whether `remaining` references, projected to take `projected_ms` alone, are worth starting the pool for: both
/// thresholds reached, inclusive (resolver-pool.ts:81-83 `shouldEngageAdaptively`).
pub(super) fn should_engage_adaptively(projected_ms: u128, remaining: usize) -> bool {
    remaining >= ADAPTIVE_ENGAGE_MIN_REFS && projected_ms >= ADAPTIVE_ENGAGE_SETTLE_MS
}
