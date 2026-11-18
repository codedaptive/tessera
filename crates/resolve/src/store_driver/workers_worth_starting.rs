//! `workers_worth_starting`: how many workers a run's remaining work pays for.

/// The time a further worker has to take off the work, in ms, to be worth starting (resolver-pool.ts:95-100
/// `RESOLVE_WORK_PER_WORKER_MS`).
const RESOLVE_WORK_PER_WORKER_MS: u128 = 2_000;

/// The workers worth starting for work projected to take `projected_ms` alone: one per started 2 s
/// (resolver-pool.ts:102-105 `resolveWorkersWorthStarting`).
pub(super) fn workers_worth_starting(projected_ms: u128) -> usize {
    usize::try_from(projected_ms.div_ceil(RESOLVE_WORK_PER_WORKER_MS)).unwrap_or(usize::MAX)
}
