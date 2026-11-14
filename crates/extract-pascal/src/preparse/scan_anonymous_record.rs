//! `scan_anonymous_record`: pascal-preparse.ts:937-957.

use super::anonymous_record_decl_start::anonymous_record_decl_start;
use super::chars::{EQ, RPAREN, SEMI};
use super::lower_word_at::lower_word_at;
use super::not_in_record_fields::not_in_record_fields;
use super::record_end::record_end;
use super::skip_trivia::skip_trivia;
use super::token_end_before::token_end_before;
use super::unit_at::unit_at;
use super::word_start_before::word_start_before;

/// At a `record` keyword from `start` to `end`, recognize the declaration of a field, variable or typed constant of
/// an anonymous record type, followed by its `;`, a typed constant's `=`, or the `)` or `end` after a last field. The
/// `record` (or the `packed` before it) is written over by `string`, a type the grammar knows, and the fields after it
/// are ranged through its `end`, so the declaration keeps its name and a typed constant its value. A last field's
/// record gets a `;` written over its `end`: Pascal lets that `;` go but the grammar needs it. Returns the index to
/// resume from.
pub(crate) fn scan_anonymous_record(
    s: &[u16],
    start: usize,
    end: usize,
    ranges: &mut Vec<(usize, usize)>,
    words: &mut Vec<(usize, usize, &'static str)>,
) -> usize {
    if anonymous_record_decl_start(s, start).is_none() {
        return end;
    }
    let first = lower_word_at(s, skip_trivia(s, end));
    if first.is_empty() || not_in_record_fields(&first) {
        return end; // `<T: record>`, `R: record;`
    }
    let Some(close) = record_end(s, end) else { return end };
    let next = skip_trivia(s, close);
    let c = unit_at(s, next);
    let last = lower_word_at(s, next) == "end";
    if c != SEMI && c != EQ && c != RPAREN && !last {
        return end;
    }
    let at = word_start_before(s, token_end_before(s, start))
        .filter(|&packed| lower_word_at(s, packed) == "packed")
        .unwrap_or(start);
    words.push((at, at + 6, "string"));
    if last {
        ranges.push((at + 6, close - 3));
        words.push((close - 3, close, ";"));
    } else {
        ranges.push((at + 6, close));
    }
    close
}
