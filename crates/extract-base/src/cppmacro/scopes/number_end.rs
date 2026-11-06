//! `number_end`: past a number, as the brace scanner reads one.

use super::scope_word_end;

/// Past the number starting at `at` in `view` (a digit, or a `.` before one): identifier units and `.`, a digit
/// separator (`1'000'000`) before an identifier unit, and a sign after an exponent letter (`1e+5`, `0x1p-3`).
pub(crate) fn number_end(view: &[u8], at: usize) -> usize {
    let word_char = |c: u8| c.is_ascii_digit() || scope_word_end(&[c], 0).is_some();
    let mut j = at + 1;
    while j < view.len() {
        let d = view[j];
        if word_char(d) || d == b'.' {
            j += 1;
        } else if d == b'\'' && view.get(j + 1).is_some_and(|&e| word_char(e)) {
            j += 2;
        } else if (d == b'+' || d == b'-') && matches!(view[j - 1], b'e' | b'E' | b'p' | b'P') {
            j += 1;
        } else {
            break;
        }
    }
    j
}
