//! `SearchReader::open`.

use std::path::Path;

use persistence_kit::Storage;

use super::file_identity::file_identity;
use super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;
use super::search_reader::SearchReader;
use crate::tools::search::corpus::oldest_readable_search_schema_version::OLDEST_READABLE_SEARCH_SCHEMA_VERSION;
use crate::tools::search::corpus::read_search_meta::read_search_meta;
use crate::tools::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::tools::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::tools::search::corpus::search_sidecar_path::search_sidecar_path;
use crate::tools::search::corpus::sidecar_storage::sidecar_storage;

impl SearchReader {
    /// Open the search sidecar of the index at `db_path` for reading. `Ok(None)` means search has no sidecar and
    /// searches as the fork does with FTS5 unavailable (LIKE and fuzzy only): no sidecar file, a sidecar of a format
    /// version it cannot read, or one with no corpus yet (the writer has not finished a rebuild or a commit). An error is a
    /// sidecar that is there but cannot be read.
    ///
    /// A missing sidecar is not created. The PersistenceKit connection has no open-without-create, though, so a
    /// discard deleting the file between the check and the open leaves an empty file at the path; that is noticed
    /// (`file_identity` before and after) and answered `None`; the writer's next open fills that file or its next
    /// discard deletes it.
    pub fn open(db_path: &Path) -> Result<Option<SearchReader>, String> {
        let sidecar = search_sidecar_path(db_path);
        let Some(identity) = file_identity(&sidecar) else {
            return Ok(None);
        };
        let storage = sidecar_storage(&sidecar, READER_BUSY_TIMEOUT_SECS)?;
        if file_identity(&sidecar) != Some(identity) {
            return Ok(None);
        }
        let version = storage
            .current_schema_version_for(SEARCH_KIT_ID)
            .map_err(|err| format!("search sidecar: reading its version: {err}"))?;
        if !(OLDEST_READABLE_SEARCH_SCHEMA_VERSION..=SEARCH_SCHEMA_VERSION).contains(&version) {
            return Ok(None);
        }
        let rows = storage.row_store();
        if read_search_meta(rows.as_ref())?.is_none() {
            return Ok(None);
        }
        let mut reader = SearchReader {
            sidecar,
            identity,
            _storage: storage,
            rows,
            view: None,
        };
        reader.refresh()?;
        Ok(Some(reader))
    }
}
