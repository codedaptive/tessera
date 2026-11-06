//! `without_line_comment`: the fork's `withoutLineComment`.

use super::super::lex::literal_close;
use crate::extract::js::js_view;

/// A spliced directive's `units` up to the `//` comment that ends it (a `//` in a string or character literal
/// aside); all of them when there is none.
pub(crate) fn without_line_comment(units: &[u16]) -> &[u16] {
    let view = js_view(units);
    let mut i = 0;
    while i < view.len() {
        let c = view[i];
        if c == b'"' || c == b'\'' {
            i = literal_close(&view, i) - 1;
        } else if c == b'/' && view.get(i + 1) == Some(&b'/') {
            return &units[..i];
        }
        i += 1;
    }
    units
}
