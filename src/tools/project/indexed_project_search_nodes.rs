//! `IndexedProject::search_nodes`.

use std::sync::PoisonError;

use crate::shared::NodeKind;
use crate::tools::search::rank::{search_nodes, SearchOptions, SearchResult};

use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The fork's `cg.searchNodes(query, { limit, kinds })` over this project: `rank::search_nodes` on the store,
    /// the node catalog and the search sidecar, with the project's name tokens. An empty `kinds` keeps every kind.
    /// A sidecar that is there but cannot be read is searched without (LIKE and fuzzy only, as the fork with FTS5
    /// unavailable). `Err` when the catalog or the hits could not be read from the store.
    pub fn search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let options = SearchOptions {
            kinds: kinds.to_vec(),
            limit,
            ..self.search_options.clone()
        };
        let store = self.graph.store();
        match self.search() {
            Ok(mut reader) => {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                search_nodes(store, &mut catalog, &mut reader, query, &options)
            }
            Err(_) => {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                search_nodes(store, &mut catalog, &mut None, query, &options)
            }
        }
    }
}
