//! `connect_queue_file`: a PersistenceKit connection to the queue file.

use std::path::Path;
use std::sync::Arc;

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};

use super::BuilderQueueError;

/// How long a queue call waits for SQLite's lock. Only the builder holding the drain lease writes the file, so a
/// wait means a stuck process, not contention.
const QUEUE_BUSY_TIMEOUT_SECS: f64 = 5.0;

/// A connection to the queue file at `path`; the Kit creates the file and its folder when missing. Nothing is
/// written yet (QueueKit's table is opened by `open_kit`).
pub(super) fn connect_queue_file(path: &Path) -> Result<Arc<dyn Storage>, BuilderQueueError> {
    let text = path
        .to_str()
        .ok_or_else(|| BuilderQueueError::InvalidPath { path: path.to_path_buf() })?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs: QUEUE_BUSY_TIMEOUT_SECS,
    };
    let storage = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok(Arc::new(storage))
}
