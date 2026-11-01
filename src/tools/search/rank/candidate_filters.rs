//! `CandidateFilters`: the hard filters every candidate source applies before its limit and offset.

use crate::shared::{Language, NodeKind};
use crate::tools::search::query::FieldFilters;

/// The kinds and languages (the options' merged with the query's, empty meaning all) and the `path:`/`name:`
/// filters of one search. The fork's sources put the first two in SQL (`kind IN`, `language IN`) and page what the
/// third lets through (`readFilteredPage`, queries.ts:1926-1945); here every source asks `admits` in its own order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CandidateFilters {
    /// Kinds to keep; empty keeps all.
    pub kinds: Vec<NodeKind>,
    /// Languages to keep; empty keeps all.
    pub languages: Vec<Language>,
    /// The `path:`/`name:` filters (lowercased), when the query has any.
    pub fields: Option<FieldFilters>,
}
