//! `skip_blank_and_comments`: the macro-method pass's `skipBlankAndComments`.

use super::super::super::text::block_comment_end;
use super::super::super::super::js::index_of;
use super::skip_blank;

/// Past the whitespace and comments at `at` in `view`; a `//` comment ends at its newline (no continuation).
pub(crate) fn skip_blank_and_comments(view: &[u8], at: usize) -> usize {
    let mut i = at;
    loop {
        i = skip_blank(view, i);
        let rest = view.get(i..).unwrap_or_default();
        if rest.starts_with(b"//") {
            i = index_of(view, b"\n", i).unwrap_or(view.len());
        } else if rest.starts_with(b"/*") {
            i = block_comment_end(view, i + 2);
        } else {
            return i;
        }
    }
}
