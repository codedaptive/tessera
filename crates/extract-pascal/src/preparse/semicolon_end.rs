//! `semicolon_end`: pascal-preparse.ts:216-236.

use super::chars::{LBRACKET, LPAREN, RBRACKET, RPAREN, SEMI};
use super::comment_or_string_end::comment_or_string_end;

/// The index after the first `;` from `i` outside parentheses and brackets (strings and comments skipped), or `None`
/// when none starts within `max` units of `i`.
pub(crate) fn semicolon_end(s: &[u16], mut i: usize, max: usize) -> Option<usize> {
    let limit = s.len().min(i + max);
    let mut depth = 0i32;
    while i < limit {
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        match s[i] {
            LPAREN | LBRACKET => depth += 1,
            RPAREN | RBRACKET => depth -= 1,
            SEMI if depth <= 0 => return Some(i + 1),
            _ => {}
        }
        i += 1;
    }
    None
}
