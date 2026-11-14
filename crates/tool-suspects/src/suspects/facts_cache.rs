//! `FactsCache`: the per-call answers of a `SuspectFacts` (the fork's `definitionsCache` and `importsCache`).

use super::{CargoMember, SuspectFacts};
use std::collections::HashMap;

/// One ranking's view of the facts: the workspace members read once, and each definitions count and import list
/// asked at most once per key, as the fork's prepared statements behind their caches are.
pub(crate) struct FactsCache<'a> {
    pub(crate) facts: &'a dyn SuspectFacts,
    pub(crate) members: Vec<CargoMember>,
    /// Keyed by (language, name).
    pub(crate) definitions_by_key: HashMap<(String, String), usize>,
    pub(crate) imports_by_file: HashMap<String, Vec<String>>,
}
