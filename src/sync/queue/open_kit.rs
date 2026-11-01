//! `open_kit`: a QueueKit queue on the queue file.

use std::path::Path;
use std::sync::Arc;

use persistence_kit::Storage;
use queuekit::{PersistenceKitBackend, QueueKit};

use super::connect_queue_file::connect_queue_file;
use super::BuilderQueueError;

/// A connection to the queue file at `path` with QueueKit's table created or migrated, as a QueueKit queue, and
/// the storage under it for the calls the facade does not offer (`prune_done`).
pub(super) fn open_kit(
    path: &Path,
) -> Result<(QueueKit<PersistenceKitBackend>, Arc<dyn Storage>), BuilderQueueError> {
    let storage = connect_queue_file(path)?;
    PersistenceKitBackend::open_schema(storage.as_ref())
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    Ok((QueueKit::new(PersistenceKitBackend::new(storage.clone())), storage))
}
