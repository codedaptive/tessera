//! Miss diagnostics use live segment names in the vocabulary primary-key order, before deduplication.

use super::NodeCatalog;

impl NodeCatalog {
    pub(crate) fn segment_candidate_names(&self, words: &[String], limit: usize) -> Vec<String> {
        self.live_segments
            .iter()
            .filter(|(segment, _)| words.contains(segment))
            .flat_map(|(_, names)| names.iter().cloned())
            .take(limit)
            .collect()
    }
}
