//! `SearchBudgets::filter_only`: filter-only `L*5` (queries.ts:1815, :1971-1973).

use super::filtered_page_limit::filtered_page_limit;
use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;
use super::sqlite_limit::sqlite_limit;

impl SearchBudgets {
    /// Compute the filter-only page when selected: JS limits use filtered-page equality with fields
    /// and SQLite coercion otherwise, returning a rejected SQLite limit as the search's error.
    pub(crate) fn filter_only(&self) -> Result<usize, String> {
        match self.limit {
            SearchLimit::Count(n) => Ok(n * 5),
            SearchLimit::Js(value) if self.has_fields => Ok(filtered_page_limit(value * 5.0)),
            SearchLimit::Js(value) => sqlite_limit(value * 5.0),
        }
    }
}
