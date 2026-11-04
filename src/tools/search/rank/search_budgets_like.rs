//! `SearchBudgets::like`: LIKE `L` (queries.ts:2287-2293), after the gate (:2234-2240).

use super::filtered_page_limit::filtered_page_limit;
use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;
use super::sqlite_limit::sqlite_limit;

impl SearchBudgets {
    /// Compute LIKE's page only after its gate passes: JS limits use filtered-page equality with fields
    /// and SQLite coercion otherwise, returning a rejected SQLite limit as the search's error.
    pub(crate) fn like(&self) -> Result<usize, String> {
        match self.limit {
            SearchLimit::Count(n) => Ok(n),
            SearchLimit::Js(value) if self.has_fields => Ok(filtered_page_limit(value)),
            SearchLimit::Js(value) => sqlite_limit(value),
        }
    }
}
