//! The fork's `tagExpressionAt` (cfml-extractor.ts).

use super::TagExpression;

/// The expression of `exprs` (sorted, as `tag_expression_source` leaves them) containing a position of the
/// synthesized source: by binary search, the last one starting at or before (`row`, `column`); the first when none
/// does. `None` only for an empty list.
pub(super) fn tag_expression_at(exprs: &[TagExpression], row: u32, column: u32) -> Option<&TagExpression> {
    let (mut lo, mut hi, mut found) = (0usize, exprs.len(), 0usize);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let e = &exprs[mid];
        if e.row < row || (e.row == row && e.text_column <= column) {
            found = mid;
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    exprs.get(found)
}
