//! `TailRewrite`: a migration step that re-parks failed references under the tails the current version gives.

/// A tail rewrite (migrations 12 to 14): select the rows whose tail an older version computed differently, compute
/// each row's tail now with `reference_name_tail`, and write it back with `update_sql`.
///
/// `select_sql` returns `id` and `reference_name`, then `reference_kind` when `reference_kind` below is `None`,
/// then `name_tail` when `only_when_changed` is set; the columns appear in that order and nothing else does.
/// `update_sql` takes the new tail, then the row id. `TailRewrite::new_tail` decides what a row gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TailRewrite {
    /// `UPDATE unresolved_refs SET name_tail = ? WHERE id = ?`.
    pub update_sql: &'static str,
    /// The rows to look at.
    pub select_sql: &'static str,
    /// The reference kind every selected row has, or `None` when the query returns each row's `reference_kind`.
    pub reference_kind: Option<&'static str>,
    /// Write a row only when its tail changes (v13, v14). v12 writes every selected row.
    pub only_when_changed: bool,
}
