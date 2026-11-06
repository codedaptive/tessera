//! `matching`: the macro-method pass's `matching`.

use super::literal_close;

/// The offset of the `close` that matches the `open` at `from` in `view`, nested pairs and string and character
/// literals inside skipped; None when the text ends first.
pub(crate) fn matching(view: &[u8], from: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = from;
    while i < view.len() {
        let c = view[i];
        if c == b'"' || c == b'\'' {
            i = literal_close(view, i) - 1;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}
