//! `SweepReport`: what one sweep of the registry did (fork 4fdda779 teardown.ts `sweepWorktrees`' result and its
//! `warn` lines).

/// The roots one `sweep_worktrees` unregistered, and one message per root whose teardown or common-dir update
/// failed (that root stays registered for the next sweep).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SweepReport {
    /// The canonical roots this sweep unregistered, in registry order.
    pub torn: Vec<String>,
    /// One message per root whose teardown or common-dir update failed.
    pub failures: Vec<String>,
}
