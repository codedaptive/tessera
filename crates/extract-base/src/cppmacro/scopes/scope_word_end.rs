//! `scope_word_end`: the brace scanner's `wordEnd`.

/// Whether `c` may start an identifier for the brace scanner: an ASCII letter, `_`, `$` or any non-ASCII unit.
fn is_word_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80
}

/// The end of the identifier starting at `at` in `view` (its start units as `is_word_start` takes them, then those
/// and digits), or None when none starts there.
pub(crate) fn scope_word_end(view: &[u8], at: usize) -> Option<usize> {
    if !view.get(at).is_some_and(|&c| is_word_start(c)) {
        return None;
    }
    let mut j = at + 1;
    while view.get(j).is_some_and(|&c| is_word_start(c) || c.is_ascii_digit()) {
        j += 1;
    }
    Some(j)
}
