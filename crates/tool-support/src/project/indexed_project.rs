//! `IndexedProject`: the tools' open project.

use std::path::PathBuf;
use std::sync::Mutex;

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;

use super::index_stat::IndexStat;

/// One indexed project as the server's open-project table holds it (`ProjectHandle`), opened by
/// `open_indexed_project`: its canonical root, the index read through a `StoreGraph` (whose `Store` was opened with
/// `Store::open_reader`, so the server never takes the builder's lock), the search sidecar's reader, and the stat of
/// the index files taken when it opened. Closing is dropping, as the table does; `close` does it explicitly.
///
/// No sidecar (none written yet, a format this Tessera cannot read, no corpus yet) is the fork with FTS5 unavailable:
/// search answers by LIKE and fuzzy only. `search` tries to open one again on each use while there is none.
pub struct IndexedProject {
    /// The canonical root the project was opened for.
    pub(super) root: PathBuf,
    /// The index file (`store::location::database_path` of the root).
    pub(super) db_path: PathBuf,
    /// The graph and the store reader under it.
    pub(super) graph: StoreGraph,
    /// The search sidecar's reader; `None` while there is none to read.
    pub(super) search: Mutex<Option<SearchReader>>,
    /// The store's node catalog the node search reads (`search_nodes`), loaded on the first search and reloaded when
    /// the store's revision moves. Locked after `search` whenever both are held.
    pub(super) catalog: Mutex<NodeCatalog>,
    /// The project's search settings: its name tokens (`derive_project_name_tokens`); each search sets its own kinds
    /// and limit.
    pub(super) search_options: SearchOptions,
    /// The index files' stat when the project opened.
    pub(super) opened_stat: IndexStat,
}
