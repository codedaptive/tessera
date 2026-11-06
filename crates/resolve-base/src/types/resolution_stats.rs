//! `ResolutionStats`: the counts a resolution run reports.

use std::collections::BTreeMap;

/// Counts of one resolution run. `by_method` is keyed by `ResolvedBy::as_str`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResolutionStats {
    pub total: usize,
    pub resolved: usize,
    pub unresolved: usize,
    pub by_method: BTreeMap<String, usize>,
}
