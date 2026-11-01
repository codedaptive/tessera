//! `SearchOptions`: what a node search is asked for beside its query.

use std::collections::HashSet;
use std::sync::Arc;

use crate::shared::{Language, NodeKind};

/// The fork's `SearchOptions` (types.ts) as `searchNodes` reads it (`kinds`, `languages`, `limit`, `offset`), plus the
/// two project settings the fork's `QueryBuilder` holds and its rescoring reads: the project-name tokens (#720) and
/// the `deprioritize` path predicate (#982). `Default` is the fork's: limit 100, offset 0, no kinds or languages (every
/// one), no project-name tokens, nothing deprioritized.
#[derive(Clone)]
pub struct SearchOptions {
    /// Node kinds to keep; empty keeps every kind. Merged with the query's `kind:` filters (union).
    pub kinds: Vec<NodeKind>,
    /// Languages to keep; empty keeps every language. Merged with the query's `lang:` filters (union).
    pub languages: Vec<Language>,
    /// How many results to return.
    pub limit: usize,
    /// How many candidates of the first source that answers to skip (the fork pages each source, not the result).
    pub offset: usize,
    /// The project-name tokens path scoring drops from the query (`derive_project_name_tokens`).
    pub project_name_tokens: Option<HashSet<String>>,
    /// The project's `deprioritize` predicate over file paths; `None` deprioritizes nothing.
    pub deprioritized: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
}
