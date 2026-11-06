//! `SearchBudgets::fts`: FTS `max(L*5, 100)` (queries.ts:2169, :2201-2216).

use super::filtered_page_limit::filtered_page_limit;
use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;
use super::sqlite_limit::sqlite_limit;

impl SearchBudgets {
    /// Compute the FTS over-fetch only with a sidecar. JS limits use filtered-page equality with fields
    /// and SQLite coercion otherwise; a rejected SQLite limit skips FTS without dropping the reader.
    pub(crate) fn fts(&self) -> Option<usize> {
        match self.limit {
            SearchLimit::Count(n) => Some((n * 5).max(100)),
            SearchLimit::Js(value) => {
                // JavaScript Math.max propagates NaN rather than choosing its other argument.
                let take = if value.is_nan() { value } else { (value * 5.0).max(100.0) };
                if self.has_fields {
                    Some(filtered_page_limit(take))
                } else {
                    sqlite_limit(take).ok()
                }
            }
        }
    }
}
