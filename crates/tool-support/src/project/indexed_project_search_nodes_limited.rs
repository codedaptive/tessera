//! `IndexedProject::search_nodes_limited`: project node search with a Rust count or JS number.

use std::sync::PoisonError;

use ::shared::NodeKind;
use ::search::search::rank::search_nodes_core;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchOptions;
use ::search::search::rank::SearchResult;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Search with the supplied kinds and limit, the project's settings and catalog, and its sidecar if available.
    /// `unknown_kind` keeps kind filtering on even without supplied kinds, admitting only the query's `kind:` kinds.
    /// Read the project's current `deprioritize` patterns once per call to damp ranking for count, JS-number and raw
    /// kind searches, matching the fork's single searchNodes scoring path (queries.ts:1887-1904).
    /// On an overlay, offer the ids of the nodes the layers hold over the bottom index (`layer_ids`) beside its
    /// sidecar's hits; a store error reading them (a stale overlay) is the search's error. If opening the sidecar
    /// fails, search without it; recover a poisoned catalog lock for the next refresh.
    pub(crate) fn search_nodes_limited(
        &self,
        query: &str,
        kinds: &[NodeKind],
        unknown_kind: bool,
        limit: SearchLimit,
    ) -> Result<Vec<SearchResult>, String> {
        let options = SearchOptions {
            kinds: kinds.to_vec(),
            unknown_kind,
            deprioritized: self.deprioritized_paths(),
            layer_node_ids: self.base.is_some().then(|| self.layer_ids()).transpose()?,
            ..self.search_options.clone()
        };
        let store = self.graph.store();
        match self.search() {
            Ok(mut reader) => {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                search_nodes_core(store, &mut catalog, &mut reader, query, &options, limit)
            }
            Err(_) => {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                search_nodes_core(store, &mut catalog, &mut None, query, &options, limit)
            }
        }
    }
}
