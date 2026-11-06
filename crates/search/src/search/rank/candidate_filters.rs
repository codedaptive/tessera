//! `CandidateFilters`: the hard filters every candidate source applies before its limit and offset.

use ::shared::Language;
use ::shared::NodeKind;
use crate::search::query::FieldFilters;

/// The kinds and languages (the options' merged with the query's) and the `path:`/`name:` filters of one search.
/// Empty kinds mean all unless `unknown_kind`; empty languages mean all. The fork's sources put kinds and languages
/// in SQL (`kind IN`, `language IN`) and page what the field filters let through (`readFilteredPage`,
/// queries.ts:1926-1945); here every source asks `admits` in its own order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CandidateFilters {
    /// Kinds to keep; empty keeps all unless `unknown_kind`.
    pub kinds: Vec<NodeKind>,
    /// A raw kind names no `NodeKind`; keep the kind filter on so only listed kinds pass. Defaults to false.
    pub unknown_kind: bool,
    /// Languages to keep; empty keeps all.
    pub languages: Vec<Language>,
    /// The `path:`/`name:` filters (lowercased), when the query has any.
    pub fields: Option<FieldFilters>,
}
