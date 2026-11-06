//! `skip_scope_blank`: the brace scanner's `skipBlank`.

use super::super::text::{block_comment_end, line_comment_end};
use super::is_scan_blank;

/// Past the blanks (`is_scan_blank`), newlines and comments from `at` in `view`.
pub(crate) fn skip_scope_blank(view: &[u8], at: usize) -> usize {
    let mut i = at;
    while i < view.len() {
        let c = view[i];
        if is_scan_blank(c) || c == b'\n' {
            i += 1;
        } else if c == b'/' && view.get(i + 1) == Some(&b'/') {
            i = line_comment_end(view, i + 2);
        } else if c == b'/' && view.get(i + 1) == Some(&b'*') {
            i = block_comment_end(view, i + 2);
        } else {
            break;
        }
    }
    i
}
