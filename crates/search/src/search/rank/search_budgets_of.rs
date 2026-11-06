//! `SearchBudgets::of`: inputs for source arithmetic (queries.ts:1815, :2020-2026, :2169, :2291).

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

impl SearchBudgets {
    /// Retain the limit and field-filter mode without computing any source's budget.
    pub(crate) fn of(limit: SearchLimit, has_fields: bool) -> Self {
        Self { limit, has_fields }
    }
}
