//! `open_tier_index`: open a tier file for reading and load its postings.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::{Algorithm, InvertedIndexStore};
use persistence_kit::Storage;

use super::file_identity::file_identity;
use super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;
use super::tier_index::TierIndex;
use crate::tools::search::corpus::match_parameters::MATCH_PARAMETERS;
use crate::tools::search::corpus::sidecar_storage::sidecar_storage;

/// The tier at `path`, or `None` when there is no such file (a delta not created yet, or a base a rebuild has just
/// replaced) or it was deleted or replaced while this opened it. Opened with the Kit's `open_readonly_for_storage`: a
/// read-only connection and no DDL. The postings are loaded here, by a query with no terms (the Kit builds its whole
/// index before it looks at the query), so the tier is the state of the file now, not at some later first search,
/// and the cost (7 s at 200k nodes, design note section 4) is paid by the call whose generation check found the new
/// tier.
///
/// The PersistenceKit connection this needs creates a missing file (it has no open-without-create): a file deleted
/// between the check and the open comes back empty. That is caught by comparing `file_identity` before and after and
/// answered `None`; the empty file is left for the writer's next rebuild or discard to delete.
pub(super) fn open_tier_index(path: &Path) -> Result<Option<TierIndex>, String> {
    let Some(before) = file_identity(path) else {
        return Ok(None);
    };
    let moved = || file_identity(path) != Some(before);
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(path, READER_BUSY_TIMEOUT_SECS)?);
    let store = match InvertedIndexStore::open_readonly_for_storage(&storage) {
        Ok(store) => store,
        Err(_) if moved() => return Ok(None),
        Err(err) => return Err(format!("search sidecar: opening {}: {err}", path.display())),
    };
    if moved() {
        return Ok(None);
    }
    store.top_k(&[], 1, MATCH_PARAMETERS, Algorithm::Wand);
    let documents = store.document_count();
    Ok(Some(TierIndex { store, documents }))
}
