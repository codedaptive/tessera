//! `word_start_before`: pascal-preparse.ts:207-213.

use super::chars::AMP;
use super::is_ident_part::is_ident_part;
use super::is_ident_start::is_ident_start;
use super::unit_at::unit_at;

/// The start of the identifier that ends at `i` (its `&` escape included), or `None` when none does: no identifier
/// unit before `i`, or a run that starts with a digit.
pub(crate) fn word_start_before(s: &[u16], i: usize) -> Option<usize> {
    let mut k = i;
    while k > 0 && is_ident_part(unit_at(s, k - 1)) {
        k -= 1;
    }
    if k == i {
        return None;
    }
    if k > 0 && s[k - 1] == AMP {
        k -= 1;
    }
    is_ident_start(s[k]).then_some(k)
}
