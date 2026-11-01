//! `IndexedProject` as a `SymbolLookupHost`.

use crate::shared::Node;
use crate::store::StoreError;
use crate::tools::graph::reader::GraphReader;
use crate::tools::graph::symbol_lookup::SymbolLookupHost;

use super::indexed_project::IndexedProject;

impl SymbolLookupHost for IndexedProject {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.graph.nodes_by_name(name)
    }

    /// `search_nodes` over every kind, nodes only. A failed search yields the lookup's neutral value, but
    /// retains the failure in the graph's first-error slot so the handler reports it on this call.
    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        match IndexedProject::search_nodes(self, query, &[], limit) {
            Ok(hits) => hits.into_iter().map(|hit| hit.node).collect(),
            Err(reason) => {
                self.graph.record_error(StoreError::Unreadable {
                    path: self.db_path.clone(),
                    reason,
                });
                Vec::new()
            }
        }
    }

    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        self.graph.generated_file_predicate(paths)
    }
}
