//! `is_js_space` is JavaScript's `\s`.

use super::is_js_space::is_js_space;

// Fork dart-local-scope.ts:426,434: JavaScript's `\s` takes the ASCII blanks and the Unicode spaces, U+FEFF among them.
#[test]
fn zut_ascii_blanks_and_unicode_spaces_are_spaces() {
    for c in ['\t', '\n', '\u{b}', '\u{c}', '\r', ' ', '\u{a0}', '\u{1680}', '\u{2003}', '\u{2028}', '\u{3000}', '\u{feff}'] {
        assert!(is_js_space(c), "{c:?}");
    }
}

// Fork dart-local-scope.ts:426,434: U+0085 and U+200B are not in JavaScript's `\s`.
#[test]
fn zut_next_line_zero_width_and_letters_are_not() {
    for c in ['\u{85}', '\u{200b}', 'a', '_', '.'] {
        assert!(!is_js_space(c), "{c:?}");
    }
}
