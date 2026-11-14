//! `comment_or_string_end`: pascal-preparse.ts:141-170.

use super::chars::{LBRACE, LF, LPAREN, QUOTE, RBRACE, RPAREN, SLASH, STAR};
use super::index_of::index_of;
use super::unit_at::unit_at;

/// The index after the comment or string that starts at `i`, or `None` when none does. Pascal comments are `{…}`
/// (compiler directives included), `(*…*)` and `//…` (which ends before its line feed); an unclosed comment runs to
/// the end of `s`. A string is `'…'` with `''` for a quote, and ends before its line feed when unterminated.
pub(crate) fn comment_or_string_end(s: &[u16], i: usize) -> Option<usize> {
    let c = unit_at(s, i);
    if c == LBRACE {
        return Some(index_of(s, &[RBRACE], i + 1).map_or(s.len(), |e| e + 1));
    }
    if c == LPAREN && unit_at(s, i + 1) == STAR {
        return Some(index_of(s, &[STAR, RPAREN], i + 2).map_or(s.len(), |e| e + 2));
    }
    if c == SLASH && unit_at(s, i + 1) == SLASH {
        return Some(index_of(s, &[LF], i + 2).unwrap_or(s.len()));
    }
    if c != QUOTE {
        return None;
    }
    let mut j = i + 1;
    while j < s.len() {
        let d = s[j];
        if d == QUOTE {
            if unit_at(s, j + 1) != QUOTE {
                return Some(j + 1);
            }
            j += 2;
            continue;
        }
        if d == LF {
            return Some(j);
        }
        j += 1;
    }
    Some(j)
}
