//! `TailRewrite::new_tail`: what one selected row's tail becomes.

use super::tail_rewrite::TailRewrite;
use crate::store::reference_tail::reference_name_tail;

impl TailRewrite {
    /// The tail to write for one selected row, or `None` when the row is left as it is.
    ///
    /// `row_kind` is the row's `reference_kind` and is read only when the rewrite has no fixed kind.
    /// `current_tail` is the row's `name_tail` and is read only when the rewrite writes changed tails alone.
    /// The rewrite is idempotent: a rewritten tail rewrites to itself, so replaying the migration changes
    /// nothing.
    pub fn new_tail(
        &self,
        reference_name: &str,
        row_kind: Option<&str>,
        current_tail: Option<&str>,
    ) -> Option<String> {
        let kind = self.reference_kind.or(row_kind);
        let tail = reference_name_tail(reference_name, kind);
        if self.only_when_changed && current_tail == Some(tail.as_str()) {
            return None;
        }
        Some(tail)
    }
}
