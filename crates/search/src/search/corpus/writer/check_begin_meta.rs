//! `check_begin_meta`: confirm the sidecar still holds the meta its batch began from.

use persistence_kit::RowStore;

use crate::search::corpus::read_search_meta::read_search_meta;
use crate::search::corpus::search_meta::SearchMeta;

/// `Ok` when the `search_meta` row `rows` reads (the default when there is none) equals `begin`, the meta `begin`
/// read. A batch holds no sidecar lock between `begin` and `commit`, so `commit` calls this inside its transaction:
/// a meta changed in between means another writer wrote the sidecar, and replaying this batch over its rows would
/// write totals counted from rows that are no longer there.
pub(super) fn check_begin_meta(rows: &dyn RowStore, begin: &SearchMeta) -> Result<(), String> {
    if read_search_meta(rows)?.unwrap_or_default() == *begin {
        return Ok(());
    }
    Err("search sidecar: commit: the sidecar changed under the batch; another writer wrote it".to_string())
}
