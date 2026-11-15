//! `WatchSyncError::message`: the text a failed run carries.

use super::WatchSyncError;

impl WatchSyncError {
    /// The message, whichever the mode.
    pub fn message(&self) -> &str {
        match self {
            WatchSyncError::LockUnavailable(message)
            | WatchSyncError::Failed(message)
            | WatchSyncError::NotHeld(message) => message,
        }
    }
}
