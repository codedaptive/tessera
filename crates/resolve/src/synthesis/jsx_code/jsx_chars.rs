//! The character classes and scans the JSX lexer reads with (4fdda779 jsx-code.ts:50-107).
//!
//! The lexer reads a file as a list of chars. JavaScript reads UTF-16 units; every test below is on ASCII or on
//! "any unit past 127", which a non-BMP char and both of its surrogate halves answer the same way, so a char stands
//! for one unit. `NONE` stands for JavaScript's `NaN` past the end of the text: no class holds it.

/// What `at` gives past the text's end (JavaScript's `charCodeAt` gives `NaN`).
pub(super) const NONE: u32 = u32::MAX;

/// Keywords an expression follows: a `<` after one opens an element, a `/` a regex (jsx-code.ts:50-53).
pub(super) const BEFORE_EXPRESSION: [&str; 15] = [
    "return",
    "typeof",
    "instanceof",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "case",
    "do",
    "else",
    "yield",
    "await",
    "default",
];

/// The char at `k` as a code point, `NONE` past the end.
pub(super) fn at(src: &[char], k: usize) -> u32 {
    src.get(k).map_or(NONE, |&c| c as u32)
}

pub(super) fn is_space(c: u32) -> bool {
    matches!(c, 32 | 10 | 13 | 9 | 11 | 12 | 0xa0 | 0xfeff)
}

pub(super) fn is_id_start(c: u32) -> bool {
    (97..=122).contains(&c)
        || (65..=90).contains(&c)
        || c == 36
        || c == 95
        || (c > 127 && c != NONE && !is_space(c))
}

pub(super) fn is_id_part(c: u32) -> bool {
    is_id_start(c) || (48..=57).contains(&c)
}

/// A JSX name's characters: an identifier's, and the `-`, `.` and `:` between its parts.
pub(super) fn is_name_part(c: u32) -> bool {
    is_id_part(c) || c == 45 || c == 46 || c == 58
}

pub(super) fn skip_space(src: &[char], mut k: usize) -> usize {
    while k < src.len() && is_space(at(src, k)) {
        k += 1;
    }
    k
}

pub(super) fn name_end(src: &[char], mut k: usize) -> usize {
    while k < src.len() && is_name_part(at(src, k)) {
        k += 1;
    }
    k
}

pub(super) fn line_end(src: &[char], mut k: usize) -> usize {
    while k < src.len() && !matches!(at(src, k), 10 | 13) {
        k += 1;
    }
    k
}

/// Where `needle` next starts at or after `from` (JavaScript's `indexOf`).
pub(super) fn find_from(src: &[char], needle: &str, from: usize) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    (from..=src.len().saturating_sub(needle.len())).find(|&k| src[k..].starts_with(&needle))
}
