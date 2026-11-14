//! `class_before`: pascal-preparse.ts:982-987.

use super::is_ident_part::is_ident_part;
use super::is_space::is_space;
use super::lower_slice::lower_slice;

/// The start of the `class` word right before index `i`, past whitespace only, or `None`.
pub(crate) fn class_before(s: &[u16], i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 && is_space(s[j - 1]) {
        j -= 1;
    }
    let w = j.checked_sub(5)?;
    let starts_word = w == 0 || !is_ident_part(s[w - 1]);
    (starts_word && lower_slice(s, w, j) == "class").then_some(w)
}
