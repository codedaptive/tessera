//! `last_index_of`: JavaScript's `s.lastIndexOf(needle, from)` on UTF-16 units.

/// The last index at or before `from` where `needle` starts, or `None` (JavaScript's -1). JavaScript clamps a
/// negative `from` to 0, so a caller passes `i.saturating_sub(k)` for its `i - k`, and a `from` past the end to the
/// end.
pub(crate) fn last_index_of(s: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    let top = s.len().checked_sub(needle.len())?.min(from);
    (0..=top).rev().find(|&k| &s[k..k + needle.len()] == needle)
}
