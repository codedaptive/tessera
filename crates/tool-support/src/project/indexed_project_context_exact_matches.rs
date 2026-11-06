//! Context's exact-name channel reuses the project's revision-aware node catalog.
use super::IndexedProject;
use crate::shared::NodeKind;
use crate::tools::search::rank::SearchResult;
use std::sync::PoisonError;
impl IndexedProject {
    pub(crate) fn context_exact_matches(
        &self,
        names: &[String],
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let store = self.graph.store();
        let candidates = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(store)?;
            catalog.context_candidates(names, kinds, limit)
        };
        let ids = candidates.iter().map(|c| c.id.as_str()).collect::<Vec<_>>();
        let nodes = store
            .nodes_by_ids(&ids)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|node| (node.id.clone(), node))
            .collect::<std::collections::HashMap<_, _>>();
        Ok(candidates
            .into_iter()
            .filter_map(|c| {
                nodes.get(&c.id).cloned().map(|node| SearchResult {
                    node,
                    score: c.score,
                })
            })
            .collect())
    }
}
