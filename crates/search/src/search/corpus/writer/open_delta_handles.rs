//! `open_delta_handles`: open or create the sidecar's delta tier for writing.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;

use super::delta_handles::DeltaHandles;
use super::writer_busy_timeout::WRITER_BUSY_TIMEOUT_SECS;
use crate::search::corpus::delta_path::delta_path;
use crate::search::corpus::sidecar_storage::sidecar_storage;

/// Open the delta tier beside `sidecar` (`delta_path`) for writing, creating it when missing. The delta file gets a
/// PersistenceKit connection of its own, which puts it in WAL mode, and the Kit's store runs on that connection, so
/// readers never wait on the writer there either.
pub(super) fn open_delta_handles(sidecar: &Path) -> Result<DeltaHandles, String> {
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(
        &delta_path(sidecar),
        WRITER_BUSY_TIMEOUT_SECS,
    )?);
    let store = InvertedIndexStore::open_for_storage(&storage)
        .map_err(|err| format!("search sidecar: opening the delta tier: {err}"))?;
    Ok(DeltaHandles { storage, store })
}
