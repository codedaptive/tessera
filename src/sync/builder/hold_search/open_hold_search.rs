//! `open_hold_search`: the search sidecar writer a held root opens on its first sync.

use std::path::Path;

use crate::store::Store;
use crate::sync::{check_search, sink_warning};
use crate::tools::search::corpus::{search_sidecar_path, SearchWriter};

/// Opens the search sidecar of the index at `db_path` for writing (tools' `SearchWriter::open`), for the hold whose
/// index is `store`, and runs the startup check on it (`check_search`): a sidecar file that was not there before the
/// open (an index built with no sidecar, or one whose sidecar the builder discarded after a failed call,
/// `settle_search`) or whose stamp differs from the store's revision is rebuilt from the store. Returns the writer
/// (`None` when it could not be opened) and the warning for the result: the failed open, or the check's.
pub(in crate::sync::builder) fn open_hold_search(
    store: &Store,
    db_path: &Path,
) -> (Option<SearchWriter>, Option<String>) {
    let created = !search_sidecar_path(db_path).exists();
    let mut writer = match SearchWriter::open(db_path) {
        Ok(writer) => writer,
        Err(err) => return (None, Some(sink_warning("open", &err))),
    };
    let warning = check_search(store, &mut writer, created);
    (Some(writer), warning)
}
