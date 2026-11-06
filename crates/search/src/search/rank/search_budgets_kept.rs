//! `SearchBudgets::kept`: the guarded `slice(0, limit)` cut (queries.ts:1909-1911).

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

impl SearchBudgets {
    /// The guarded cut after rescoring: NaN never cuts, positive endpoints truncate toward zero, and negative
    /// endpoints drop a suffix of that truncated magnitude. The caller skips the cut for an empty raw query.
    pub(crate) fn kept(&self, len: usize) -> usize {
        match self.limit {
            SearchLimit::Count(n) => len.min(n),
            SearchLimit::Js(value) if value.is_nan() || len as f64 <= value => len,
            SearchLimit::Js(value) if value < 0.0 => len.saturating_sub((-value.trunc()) as usize),
            SearchLimit::Js(value) => len.min(value as usize),
        }
    }
}
