//! `skip_trivia`: pascal-preparse.ts:179.

use super::comment_or_string_end::comment_or_string_end;
use super::is_comment_start::is_comment_start;
use super::is_space::is_space;

/// The index of the first unit from `i` that is neither whitespace nor in a comment.
pub(crate) fn skip_trivia(s: &[u16], mut i: usize) -> usize {
    while i < s.len() {
        if is_space(s[i]) {
            i += 1;
        } else if is_comment_start(s, i) {
            i = comment_or_string_end(s, i).unwrap_or(s.len());
        } else {
            break;
        }
    }
    i
}
