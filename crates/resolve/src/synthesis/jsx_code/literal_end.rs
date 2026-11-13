//! Where a regex or string literal closes (4fdda779 jsx-code.ts:81-107).

use super::jsx_chars::at;

/// The `/` closing the regex literal opened at `start`, or `None` when it doesn't close on its line.
pub(super) fn regex_end(src: &[char], start: usize) -> Option<usize> {
    let mut in_class = false;
    let mut k = start + 1;
    while k < src.len() {
        match at(src, k) {
            10 | 13 => return None,
            92 => {
                k += 1;
                if matches!(at(src, k), 10 | 13) {
                    return None;
                }
            }
            91 => in_class = true,
            93 => in_class = false,
            47 if !in_class => return Some(k),
            _ => {}
        }
        k += 1;
    }
    None
}

/// The quote closing the string opened at `start`, or `None` when the string doesn't close.
pub(super) fn string_end(src: &[char], start: usize) -> Option<usize> {
    let quote = at(src, start);
    let mut k = start + 1;
    while k < src.len() {
        let c = at(src, k);
        if c == quote {
            return Some(k);
        }
        if c == 92 {
            k += if at(src, k + 1) == 13 && at(src, k + 2) == 10 {
                2
            } else {
                1
            };
        } else if c == 10 || c == 13 {
            return None;
        }
        k += 1;
    }
    None
}
