//! Explore's lexical facade supplements exact symbols with live, revision-keyed segment names.

use std::sync::PoisonError;

use super::IndexedProject;
use crate::shared::NodeKind;
use crate::tools::search::segments::extract_segment_search_words;

impl IndexedProject {
    pub(crate) fn context_segment_seeds(&self, query: &str) -> Result<Vec<String>, String> {
        let words = extract_segment_search_words(query);
        let proposed = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(self.graph.store())?;
            catalog.segment_seed_names(&words, 8)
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
            }
        }
        Ok(names)
    }
}
