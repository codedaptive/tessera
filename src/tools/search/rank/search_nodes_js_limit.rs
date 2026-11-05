//! `searchNodes` with the fork's JS-number limit (queries.ts:1777-1914).

use super::{NodeCatalog, SearchOptions, SearchResult};
use super::search_limit::SearchLimit;
use super::search_nodes_core::search_nodes_core;
use crate::store::Store;
use crate::tools::search::corpus::SearchReader;

/// Search with `limit` as the number the fork's `searchNodes` receives; the CLI's `parseInt` and `+ 1` are the
/// caller's responsibility. `options.limit` is not read.
/// Without field filters, a SQLite-rejected filter-only limit (`limit * 5`) or gate-passed LIKE limit (`limit`)
/// returns exactly `"datatype mismatch"`. Other errors can arise as in `search_nodes`.
/// A SQLite-rejected FTS limit skips FTS without discarding the sidecar reader.
pub fn search_nodes_js_limit(
    store: &Store,
    catalog: &mut NodeCatalog,
    reader: &mut Option<SearchReader>,
    query: &str,
    options: &SearchOptions,
    limit: f64,
) -> Result<Vec<SearchResult>, String> {
    search_nodes_core(store, catalog, reader, query, options, SearchLimit::Js(limit))
}
