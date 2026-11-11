//! `prefix_upper_bound`: the least string above every string that starts with a prefix.

/// The exclusive upper end of the range `[prefix, upper)` that holds exactly the strings starting with `prefix`
/// in SQLite's BINARY order (UTF-8 bytes, which is code point order): `prefix` without its trailing U+10FFFF
/// characters, with its last character replaced by the next Unicode scalar value (U+D7FF steps over the surrogates
/// to U+E000). `None` when nothing is left, so the range has no upper end. A range, not `LIKE`: SQLite's `LIKE`
/// folds ASCII case and cannot seek an index.
pub(in crate::database) fn prefix_upper_bound(prefix: &str) -> Option<String> {
    let mut upper: Vec<char> = prefix.trim_end_matches('\u{10FFFF}').chars().collect();
    let last = upper.pop()?;
    upper.push(char::from_u32(u32::from(last) + 1).unwrap_or('\u{E000}'));
    Some(upper.into_iter().collect())
}
