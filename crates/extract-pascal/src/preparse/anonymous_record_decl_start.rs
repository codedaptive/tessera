//! `anonymous_record_decl_start`: pascal-preparse.ts:851-885.

use super::chars::{COLON, COMMA, EQ, LBRACKET, RBRACKET};
use super::last_index_of::last_index_of;
use super::lower_word_at::lower_word_at;
use super::token_end_before::token_end_before;
use super::unit_at::unit_at;
use super::word_start_before::word_start_before;

/// The start of the declaration that the `record` keyword at `i` gives an anonymous type to: the first of the `Names`
/// in `Names: [packed] record` or `Names: [packed] array[…] of [packed] record`, or the `TName` in `TName = array[…]
/// of record`. `None` for a named record type (`TName = record`) and anything else.
pub(crate) fn anonymous_record_decl_start(s: &[u16], i: usize) -> Option<usize> {
    let mut j = token_end_before(s, i);
    let mut w = word_start_before(s, j);
    if let Some(packed) = w.filter(|&w| lower_word_at(s, w) == "packed") {
        j = token_end_before(s, packed);
        w = word_start_before(s, j);
    }
    let mut array = false;
    if let Some(of) = w.filter(|&w| lower_word_at(s, w) == "of") {
        j = token_end_before(s, of);
        if unit_at(s, j.wrapping_sub(1)) == RBRACKET {
            j = token_end_before(s, last_index_of(s, &[LBRACKET], j - 1)?);
        }
        let array_at = word_start_before(s, j).filter(|&w| lower_word_at(s, w) == "array")?;
        j = token_end_before(s, array_at);
        if let Some(packed) = word_start_before(s, j).filter(|&w| lower_word_at(s, w) == "packed") {
            j = token_end_before(s, packed);
        }
        array = true;
    }
    let c = unit_at(s, j.wrapping_sub(1));
    if c != COLON && !(c == EQ && array) {
        return None;
    }
    let mut start = word_start_before(s, token_end_before(s, j - 1))?;
    if c == EQ {
        return Some(start);
    }
    loop {
        let k = token_end_before(s, start);
        if unit_at(s, k.wrapping_sub(1)) != COMMA {
            return Some(start);
        }
        start = word_start_before(s, token_end_before(s, k - 1))?;
    }
}
