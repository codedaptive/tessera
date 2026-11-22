//! `open_writer_handles`: open or create the sidecar and its delta tier for writing.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;

use super::writer_handles::WriterHandles;
use crate::search::corpus::delta_path::delta_path;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema::search_schema;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::search::corpus::sidecar_storage::sidecar_storage;

/// How long the writer waits for SQLite's lock. Readers take no write lock, so only a second writer holds it for
/// long, and the builder is the only writer: a long wait is a stuck process, not contention.
const WRITER_BUSY_TIMEOUT_SECS: f64 = 30.0;

/// Open the sidecar at `sidecar` for writing, creating it and its delta tier when missing. A sidecar recorded at a
/// version above `SEARCH_SCHEMA_VERSION` (a newer Tessera wrote it) is refused before the Kit's `open` writes this
/// version's tables into it. The delta file gets a PersistenceKit connection of its own, which puts it in WAL mode,
/// and the Kit's store runs on that connection, so readers never wait on the writer there either.
pub(super) fn open_writer_handles(sidecar: &Path) -> Result<WriterHandles, String> {
    let storage = sidecar_storage(sidecar, WRITER_BUSY_TIMEOUT_SECS)?;
    let version = || {
        storage
            .current_schema_version_for(SEARCH_KIT_ID)
            .map_err(|err| format!("search sidecar: reading its version: {err}"))
    };
    let recorded = version()?;
    if recorded > SEARCH_SCHEMA_VERSION {
        return Err(format!(
            "search sidecar: {} is format {recorded}, newer than this Tessera's {SEARCH_SCHEMA_VERSION}",
            sidecar.display()
        ));
    }
    storage
        .open(&search_schema())
        .map_err(|err| format!("search sidecar: creating its tables: {err}"))?;
    let delta_storage: Arc<dyn Storage> = Arc::new(sidecar_storage(
        &delta_path(sidecar),
        WRITER_BUSY_TIMEOUT_SECS,
    )?);
    let delta = InvertedIndexStore::open_for_storage(&delta_storage)
        .map_err(|err| format!("search sidecar: opening the delta tier: {err}"))?;
    Ok(WriterHandles {
        rows: storage.row_store(),
        storage: Arc::new(storage),
        delta_storage,
        delta,
    })
}
