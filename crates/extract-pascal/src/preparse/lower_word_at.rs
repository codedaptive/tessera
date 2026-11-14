//! `lower_word_at`: pascal-preparse.ts:351.

use super::is_ident_start::is_ident_start;
use super::lower_slice::lower_slice;
use super::unit_at::unit_at;
use super::word_end::word_end;

/// The word starting at `i`, lowercased, or empty when no word starts there.
pub(crate) fn lower_word_at(s: &[u16], i: usize) -> String {
    if !is_ident_start(unit_at(s, i)) {
        return String::new();
    }
    lower_slice(s, i, word_end(s, i + 1))
}
