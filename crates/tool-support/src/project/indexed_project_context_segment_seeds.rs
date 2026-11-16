//! Explore's segment seeds: names from the store's segment vocabulary, each verified against the nodes before the
//! cap of 8 (the fork's `getSegmentMatches` verify loop, index.ts:2763-2772, called with 8 at index.ts:3294).

use std::sync::PoisonError;

use super::IndexedProject;
use ::shared::NodeKind;
use ::search::search::segments::extract_segment_search_words;

/// Seeds kept: the limit `findRelevantContext` passes to `getSegmentMatches` (index.ts:3294).
const SEEDS: usize = 8;

impl IndexedProject {
    pub fn context_segment_seeds(&self, query: &str) -> Result<Vec<String>, String> {
        let words = extract_segment_search_words(query);
        let proposed = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(self.graph.store())?;
            catalog.segment_seed_names(&words)
        };
        let mut names = Vec::new();
        for name in proposed {
            let live = self
                .graph
                .store()
                .nodes_by_name(&name)
                .map_err(|e| e.to_string())?
                .into_iter()
                .any(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import));
            if live {
                names.push(name);
                if names.len() == SEEDS {
                    break;
                }
            }
        }
        Ok(names)
    }
}
