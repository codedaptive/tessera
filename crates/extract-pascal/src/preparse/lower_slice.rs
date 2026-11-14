//! `lower_slice`: JavaScript's `s.slice(from, to).toLowerCase()`.

/// The units from `from` to `to`, lowercased the way JavaScript's `toLowerCase` does: full Unicode case mapping, so
/// the Kelvin sign (U+212A) becomes an ASCII `k` and `pac\u{212A}ed` reads as `packed`. The pre-parse slices at
/// identifier boundaries, which never split a surrogate pair of a well-formed source.
pub(crate) fn lower_slice(s: &[u16], from: usize, to: usize) -> String {
    String::from_utf16_lossy(&s[from..to]).to_lowercase()
}
