//! `SearchWriter`: the builder's side of the search sidecar.

use std::path::PathBuf;

use super::writer_handles::WriterHandles;
use crate::tools::search::corpus::search_meta::SearchMeta;

/// Writes the search sidecar of one index; the builder is its only writer. A full index calls `rebuild` with every
/// node (a new base tier); a sync calls `replace_file` and `remove_file` for each file between `begin` and `commit`
/// (the delta tier, retiring the file's earlier rows); deleting the index calls `discard`. Every call follows the
/// store's own commit: the store is the truth, and a reader that sees the sidecar one batch late only misses or
/// over-offers ids, which ranking drops when the store does not return them.
///
/// `begin`, the calls of its batch and `commit` run on one thread (PersistenceKit ties an open transaction to the
/// thread that began it). A batch left open, because a call failed or the caller stopped, is rolled back by the next
/// `begin`, `rebuild` or `discard`; a failed `replace_file` or `remove_file` rolls its batch back at once.
pub struct SearchWriter {
    /// The sidecar file (`search_sidecar_path`).
    pub(super) sidecar: PathBuf,
    /// The open connections; `None` after `discard` deleted this writer's own sidecar or a failed sidecar commit
    /// closed them, until the next call opens them again.
    pub(super) handles: Option<WriterHandles>,
    /// The totals and generations of the open batch, written by `commit`; `None` outside a batch.
    pub(super) batch: Option<SearchMeta>,
}
