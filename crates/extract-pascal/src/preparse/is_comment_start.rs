//! `is_comment_start`: pascal-preparse.ts:173.

use super::chars::{LBRACE, LPAREN, SLASH, STAR};
use super::unit_at::unit_at;

/// Whether a comment (`{`, `(*` or `//`) starts at `i`.
pub(crate) fn is_comment_start(s: &[u16], i: usize) -> bool {
    let c = unit_at(s, i);
    let next = unit_at(s, i + 1);
    c == LBRACE || (c == LPAREN && next == STAR) || (c == SLASH && next == SLASH)
}
