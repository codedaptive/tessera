//! Explore's segment seeds: the names of `IndexedProject::segment_matches` for the query's segment search words,
//! capped at 8 (the fork's `getSegmentMatches`, called with 8 at index.ts:3294). The verify loop lives in
//! `segment_matches`.

use super::IndexedProject;
use ::search::search::segments::extract_segment_search_words;

/// Seeds kept: the limit `findRelevantContext` passes to `getSegmentMatches` (index.ts:3294).
const SEEDS: usize = 8;

impl IndexedProject {
    pub fn context_segment_seeds(&self, query: &str) -> Result<Vec<String>, String> {
        Ok(self.segment_matches(&extract_segment_search_words(query), SEEDS)?.into_iter().map(|m| m.name).collect())
    }
}
