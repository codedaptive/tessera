//! `BuilderQueue::kit_call`: one QueueKit call, on a fresh connection after a failure.

use queuekit::{PersistenceKitBackend, QueueError, QueueKit};

use super::connect_queue_file::connect_queue_file;
use super::{BuilderQueue, BuilderQueueError};

impl BuilderQueue {
    /// Run `call` on the queue's backend. On a failure the connection is replaced before the error is returned, as a
    /// safeguard: PersistenceKit rolls back a failed `COMMIT` itself (`nest_commit`, docs/MOOT-KIT-ISSUES.md item 4),
    /// but if that rollback failed too, SQLite's transaction stays open and keeps the file's write lock. Dropping the
    /// old connection closes it, which rolls the open transaction back. The table already exists, so the fresh
    /// connection skips `open_schema` (it writes, and would wait on that very lock if the old connection were still
    /// open). When no fresh connection can be made, the old one stays, with its transaction if one is still open.
    pub(super) fn kit_call<T>(
        &mut self,
        call: impl FnOnce(&PersistenceKitBackend) -> Result<T, QueueError>,
    ) -> Result<T, BuilderQueueError> {
        call(self.kit.backend()).map_err(|err| {
            if let Ok(storage) = connect_queue_file(&self.path) {
                self.kit = QueueKit::new(PersistenceKitBackend::new(storage));
            }
            BuilderQueueError::Kit(err.to_string())
        })
    }
}
