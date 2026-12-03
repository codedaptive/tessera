//! Context uses the shared ranking, but never presents an actual full-text failure as a successful fallback.

use std::sync::PoisonError;

use super::IndexedProject;
use ::shared::NodeKind;
use ::search::search::rank::search_nodes;
use ::search::search::rank::SearchOptions;
use ::search::search::rank::SearchResult;

impl IndexedProject {
    pub fn context_search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let layer_node_ids = self.base.is_some().then(|| self.layer_ids()).transpose()?;
        let mut reader = self.search()?;
        let had_reader = reader.is_some();
        let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
        let results = search_nodes(
            self.graph.store(),
            &mut catalog,
            &mut reader,
            query,
            &SearchOptions {
                kinds: kinds.to_vec(),
                limit,
                deprioritized: self.deprioritized_paths(),
                layer_node_ids,
                ..self.search_options.clone()
            },
        )?;
        // The ranker drops an existing reader only after an FTS failure. Holding its lock makes that transition
        // attributable to this search. Starting without a reader still permits the normal LIKE/fuzzy channels.
        // The ranker discards the FTS cause, so this transition can report only a generic context error.
        if had_reader && reader.is_none() {
            return Err(format!("context search: full-text search failed for {query:?}"));
        }
        Ok(results)
    }
}
