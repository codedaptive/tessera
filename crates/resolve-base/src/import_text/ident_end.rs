//! `ident_end`: where the JavaScript identifier at a position ends.

use super::is_id_continue::is_id_continue;
use super::is_id_start::is_id_start;

/// The byte offset after the identifier starting at `i` (greedy), or `None` when none starts there.
pub(super) fn ident_end(s: &str, i: usize) -> Option<usize> {
    let mut chars = s[i..].char_indices();
    let (_, first) = chars.next()?;
    if !is_id_start(first) {
        return None;
    }
    let mut end = i + first.len_utf8();
    for (offset, c) in chars {
        if !is_id_continue(c) {
            return Some(i + offset);
        }
        end = i + offset + c.len_utf8();
    }
    Some(end)
}
