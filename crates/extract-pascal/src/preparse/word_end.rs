//! `word_end`: pascal-preparse.ts:130.

use super::is_ident_part::is_ident_part;

/// The index after the identifier characters that run from `i`.
pub(crate) fn word_end(s: &[u16], mut i: usize) -> usize {
    while i < s.len() && is_ident_part(s[i]) {
        i += 1;
    }
    i
}
