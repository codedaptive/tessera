//! `SearchBudgets::fuzzy_stop`: fuzzy's `results.length >= L` stop (queries.ts:2026, :2048).

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

impl SearchBudgets {
    /// Positive fractional limits stop at their ceiling; nonpositive limits stop before the first name.
    /// NaN and +Infinity never stop, represented by usize::MAX, regardless of field filters.
    pub(crate) fn fuzzy_stop(&self) -> usize {
        match self.limit {
            SearchLimit::Count(n) => n,
            SearchLimit::Js(value) if value.is_nan() => usize::MAX,
            SearchLimit::Js(value) => value.ceil() as usize,
        }
    }
}
