//! `index_of`: JavaScript's `indexOf(needle, from)`, on a `js_view`.

/// The offset of the first `needle` in `view` at or after `from`; None when there is none or `from` is past the
/// end. `needle` is ASCII, so a match on the view is a match on the string.
pub(crate) fn index_of(view: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    view.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|at| at + from)
}
