//! `open_hold_search`: a project's search writer opened with its startup check.

use std::path::Path;

use ::store::Store;
use crate::check_search;
use crate::sink_warning;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::corpus::SearchWriter;

/// Opens a search writer for the sidecar of `store` at `db_path` and checks its stamp (`check_search`). A missing
/// sidecar, or one stamped at a different store revision, is rebuilt from the store. An existing unstamped sidecar
/// claims no revision and is accepted as it is. Returns the writer (`None` when opening it failed) and any
/// open/check warning. Retained builder holds (`take_hold_search`) and one-shot syncs use this when they have no
/// writer to reuse.
pub fn open_hold_search(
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
