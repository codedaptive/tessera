//! `IndexedProject::search_nodes_limited`: project node search with a Rust count or JS number.

use std::sync::PoisonError;

use crate::shared::NodeKind;
use crate::tools::search::rank::{search_nodes_core, SearchLimit, SearchOptions, SearchResult};

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// Search with the supplied kinds and limit, the project's settings and catalog, and its sidecar if available.
    /// Read the project's current `deprioritize` patterns once per call to damp ranking for both `search_nodes`
    /// (count) and `search_nodes_js_limit` (JS number), matching the fork's single searchNodes scoring path
    /// (queries.ts:1887-1904).
    /// If opening the sidecar fails, search without it; recover a poisoned catalog lock for the next refresh.
    pub(crate) fn search_nodes_limited(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: SearchLimit,
    ) -> Result<Vec<SearchResult>, String> {
        let options = SearchOptions {
            kinds: kinds.to_vec(),
            deprioritized: self.deprioritized_paths(),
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
