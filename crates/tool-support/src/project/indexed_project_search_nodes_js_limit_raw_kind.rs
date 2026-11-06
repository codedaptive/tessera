//! `IndexedProject::search_nodes_js_limit_raw_kind`: the fork's CLI raw kind search at 4fdda779.

use super::indexed_project::IndexedProject;
use ::shared::NodeKind;
use ::search::search::rank::SearchLimit;
use ::search::search::rank::SearchResult;

impl IndexedProject {
    /// Search with the CLI's raw `--kind`. The caller performs `parseInt` and `+ 1` (codegraph.ts:1515, :1519),
    /// as for `search_nodes_js_limit`; `Search failed:` is also the caller's prefix (codegraph.ts:1569-1570).
    /// None and an empty string add no kind restriction (`options.kind ? [options.kind as any] : undefined`, :1520).
    /// Known kinds parse case-sensitively as in `parse_query`; kinds union with the text's `kind:` filters
    /// (queries.ts:1965-1968). Kinds are read only as SQL `kind IN (...)` (:2042-2044, :2147-2149, :2216-2218,
    /// :2418-2420, :2504-2506), so an unknown kind answers as a known kind with no rows, including NaN limit errors.
    /// These citations are pinned to the fork at 4fdda779; limit checks occur only on paths that bind a limit.
    /// An impossible `name:` or `path:` filter can return before a limit check.
    pub fn search_nodes_js_limit_raw_kind(
        &self,
        query: &str,
        kind: Option<&str>,
        limit: f64,
    ) -> Result<Vec<SearchResult>, String> {
        match kind {
            None | Some("") => self.search_nodes_limited(query, &[], false, SearchLimit::Js(limit)),
            Some(kind) => match kind.parse::<NodeKind>() {
                Ok(kind) => self.search_nodes_limited(query, &[kind], false, SearchLimit::Js(limit)),
                Err(_) => self.search_nodes_limited(query, &[], true, SearchLimit::Js(limit)),
            },
        }
    }
}
