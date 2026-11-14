//! `record_end`: pascal-preparse.ts:892-928.

use super::chars::{EQ, LBRACKET, LPAREN, QUOTE, RBRACKET, RPAREN};
use super::comment_or_string_end::comment_or_string_end;
use super::is_ident_start::is_ident_start;
use super::is_space::is_space;
use super::lower_slice::lower_slice;
use super::not_in_record_fields::not_in_record_fields;
use super::word_end::word_end;

/// An anonymous record longer than this, `record` to `end`, is left alone.
const MAX_RECORD_LENGTH: usize = 20000;

/// The index after the `end` closing a record whose fields start at `i`, or `None` when they hold what a record's
/// fields can't, or no `end` starts within `MAX_RECORD_LENGTH` units. A word like `procedure` or `object` is part of a
/// field's type after `:`, `of` or `to` (`OnIdle: procedure of object`, `Get: reference to function: Integer`, `Args:
/// array of const`), and words in brackets are a routine type's parameters.
pub(crate) fn record_end(s: &[u16], mut i: usize) -> Option<usize> {
    let limit = s.len().min(i + MAX_RECORD_LENGTH);
    let mut depth = 1u32;
    let mut brackets = 0i32;
    let mut prev = String::new(); // the token before: a word lowercased, or its character
    while i < limit {
        if let Some(k) = comment_or_string_end(s, i) {
            if s[i] == QUOTE {
                prev = "'".to_string();
            }
            i = k;
            continue;
        }
        let c = s[i];
        if is_ident_start(c) {
            let e = word_end(s, i + 1);
            let word = lower_slice(s, i, e);
            if brackets == 0 {
                match word.as_str() {
                    "end" => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(e);
                        }
                    }
                    "record" => depth += 1,
                    w if not_in_record_fields(w) && !matches!(prev.as_str(), ":" | "of" | "to") => return None,
                    _ => {}
                }
            }
            prev = word;
            i = e;
            continue;
        }
        match c {
            LPAREN | LBRACKET => brackets += 1,
            RPAREN | RBRACKET => brackets -= 1,
            EQ if brackets == 0 => return None,
            _ => {}
        }
        if !is_space(c) {
            prev = String::from_utf16_lossy(&[c]);
        }
        i += 1;
    }
    None
}
