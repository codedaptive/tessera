//! Why a server could not start.

/// What `Daemon::start` reports. `LockHeld` is the expected outcome of a race (another candidate holds the
/// lock, so this one is redundant); `Failed` is anything else (no socket could be bound, the lock could not be
/// written or changed hands), with its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DaemonStartError {
    /// Another server holds the lock; its pid when the lock record could be read.
    LockHeld {
        pid: Option<u32>,
    },
    Failed(String),
}
