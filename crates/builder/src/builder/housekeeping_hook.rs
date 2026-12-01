//! `HousekeepingHook`: the housekeeping sweep a builder service is given.

use std::sync::Arc;

/// One pass of the housekeeping sweep (the fork's `EngineHousekeeping.runPass`: tear down the indexes whose
/// worktree is gone, release the held roots whose index vanished). The service keeps it and does not call it; the
/// builder's own pass runs as the maintenance window's remove-gone step.
pub type HousekeepingHook = Arc<dyn Fn() + Send + Sync>;
