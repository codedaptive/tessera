//! Store contention budget for one-shot CLI writers.

/// Matches the normal store writer's 30-second busy timeout; writer ownership is acquired separately.
pub(crate) const INDEX_COMMAND_BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
