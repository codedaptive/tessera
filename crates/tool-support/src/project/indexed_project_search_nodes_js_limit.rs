//! `IndexedProject::search_nodes_js_limit` (queries.ts:1777-1914).

use super::indexed_project::IndexedProject;
use ::shared::NodeKind;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchResult;

impl IndexedProject {
    /// Search with `limit` as the number the fork's `searchNodes` receives; the caller performs the CLI's
    /// `parseInt` and `+ 1`. The project's `options.limit` is not read.
    /// Without field filters, a SQLite-rejected filter-only limit (`limit * 5`) or gate-passed LIKE limit (`limit`)
    /// returns exactly `"datatype mismatch"`. A SQLite-rejected FTS limit skips FTS without dropping the reader;
    /// unreadable sidecars fall back to LIKE/fuzzy, and catalog, layer-id (on an overlay) or final-hit read failures return `Err`.
    pub fn search_nodes_js_limit(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: f64,
    ) -> Result<Vec<SearchResult>, String> {
        self.search_nodes_limited(query, kinds, false, SearchLimit::Js(limit))
    }
}
