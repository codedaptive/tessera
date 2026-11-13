//! `is_dead_staging`: whether a staging file was left by a seeder that died.

use super::staging_pid;

/// True when `name` is a staging file (`staging_pid`) whose seeder is neither this process (`own_pid`) nor alive.
/// A copy whose seeder lives may be in progress and is kept (the fork's `removeDeadSeedStaging`, seed.ts:356-371).
/// Pid 0 is never taken as dead (the fork removes it): no seeder runs as it, so the name is not one a seed made.
pub fn is_dead_staging(name: &str, own_pid: u32, alive: &dyn Fn(u32) -> bool) -> bool {
    staging_pid(name).is_some_and(|pid| pid != 0 && pid != own_pid && !alive(pid))
}
