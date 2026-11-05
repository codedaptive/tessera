//! `open_kit`: a QueueKit queue on the queue file.

use std::path::Path;

use queuekit::{PersistenceKitBackend, QueueKit};

use super::connect_queue_file::connect_queue_file;
use super::BuilderQueueError;

/// A QueueKit queue connected to the file at `path`, with the Kit's table created or migrated.
pub(super) fn open_kit(path: &Path) -> Result<QueueKit<PersistenceKitBackend>, BuilderQueueError> {
    let storage = connect_queue_file(path)?;
    PersistenceKitBackend::open_schema(storage.as_ref())
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok(QueueKit::new(PersistenceKitBackend::new(storage)))
}
