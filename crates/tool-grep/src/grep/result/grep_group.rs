use super::{GrepHit, GrepSymbolRef};

/// Port of grep-core.ts `GrepGroup`: one group of hits, with a `None` symbol for hits given no enclosing symbol.
/// Plain data; its JSON is written by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepGroup {
    pub symbol: Option<GrepSymbolRef>,
    pub path: String,
    pub in_degree: usize,
    pub hits: Vec<GrepHit>,
    pub questionable_in_degree: Option<usize>,
    pub stale: bool,
}
