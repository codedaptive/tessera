//! Per-source limits and the final cut for `searchNodes` (queries.ts:1815-1911).

use super::search_limit::SearchLimit;

/// Each source computes its budget only when selected, so unused arithmetic and SQL errors do not run.
pub(crate) struct SearchBudgets {
    pub(super) limit: SearchLimit,
    pub(super) has_fields: bool,
}
