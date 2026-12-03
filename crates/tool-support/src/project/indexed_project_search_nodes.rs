//! `IndexedProject::search_nodes`.

use ::shared::NodeKind;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchResult;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The fork's `cg.searchNodes(query, { limit, kinds })` over this project. Delegates to `search_nodes_limited`
    /// with a count limit; it calls `rank::search_nodes_core` on the store, catalog and available sidecar, using the
    /// project's search options, supplied kinds and per-call `deprioritize` predicate. Empty `kinds` adds no kind
    /// restriction, though the query can supply one. If the sidecar cannot be opened or read, search continues without
    /// it. Returns `Err` if the catalog refresh, the layer ids read (on an overlay) or the final hit read fails.
    pub fn search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        self.search_nodes_limited(query, kinds, false, SearchLimit::Count(limit))
    }
}
