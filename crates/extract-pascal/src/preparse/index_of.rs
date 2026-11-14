//! `index_of`: JavaScript's `s.indexOf(needle, from)` on UTF-16 units.

/// The first index at or after `from` where `needle` starts, or `None` (JavaScript's -1). A `from` past the end
/// finds nothing.
pub(crate) fn index_of(s: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if from > s.len() {
        return None;
    }
    s[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}
