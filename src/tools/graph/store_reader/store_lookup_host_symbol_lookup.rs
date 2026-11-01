//! `SymbolLookupHost` for `StoreLookupHost`.

use std::collections::HashSet;

use crate::extract::is_generated_file;
use crate::shared::Node;
use crate::tools::graph::reader::GraphReader;
use crate::tools::graph::symbol_lookup::SymbolLookupHost;
use crate::tools::search::corpus::SearchReader;
use crate::tools::search::rank::{search_nodes, SearchOptions};

use super::store_lookup_host::StoreLookupHost;

impl SymbolLookupHost for StoreLookupHost {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.graph.nodes_by_name(name)
    }

    /// The fork's `cg.searchNodes(query, { limit })` with the project's settings, nodes only. A lock poisoned by a
    /// panic in another search is still used: the catalog and reader are brought up to date by the next search.
    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        let mut state = match self.search.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        let (catalog, reader) = &mut *state;
        if reader.is_none() {
            match SearchReader::open(&self.db_path) {
                Ok(opened) => *reader = opened,
                Err(err) => self.keep_error(err),
            }
        }
        let options = SearchOptions {
            limit,
            ..self.options.clone()
        };
        match search_nodes(&self.graph.store, catalog, reader, query, &options) {
            Ok(results) => results.into_iter().map(|r| r.node).collect(),
            Err(err) => {
                self.keep_error(err);
                Vec::new()
            }
        }
    }

    /// The fork's `generatedPredicateFor`: a path the index flagged generated (its header said so) among `paths`,
    /// read once here, or one whose name follows a generator's convention (`is_generated_file`). A path outside
    /// `paths` is judged by its name alone. A file the store cannot read counts as not flagged.
    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        let unique: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let flagged: HashSet<String> = unique
            .into_iter()
            .filter(|path| {
                let record = self.graph.settle(self.graph.store.file_by_path(path), None);
                record.is_some_and(|f| f.generated == Some(true))
            })
            .map(str::to_string)
            .collect();
        Box::new(move |path: &str| flagged.contains(path) || is_generated_file(path))
    }
}
