//! `scope_paren_end`: the brace scanner's `parenGroupEnd`.

use super::quoted_end;

/// Past the `(…)` group whose `(` is at `open` in `view`, nested groups and string and character literals inside
/// it skipped; None when it is not closed.
pub(crate) fn scope_paren_end(view: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = open;
    while j < view.len() {
        match view[j] {
            b'"' | b'\'' => j = quoted_end(view, j) - 1,
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}
