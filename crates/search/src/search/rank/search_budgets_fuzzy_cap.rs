//! `SearchBudgets::fuzzy_cap`: the fuzzy follow-up cap (queries.ts:2020-2021).

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

impl SearchBudgets {
    /// The number of near names looked up without field filters: `slice(0, max(L*2, 50))`.
    /// Saturating float conversion gives its nonnegative endpoint; NaN keeps no names and +Infinity all.
    pub(crate) fn fuzzy_cap(&self) -> usize {
        match self.limit {
            SearchLimit::Count(n) => (n * 2).max(50),
            SearchLimit::Js(value) if value.is_nan() => 0,
            SearchLimit::Js(value) => (value * 2.0).max(50.0) as usize,
        }
    }
}
