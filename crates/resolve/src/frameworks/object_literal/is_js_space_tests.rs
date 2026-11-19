use super::is_js_space::is_js_space;

// JavaScript's `\s` (ECMA-262 WhiteSpace and LineTerminator), which the fork's patterns use throughout
// (4fdda779 name-matcher.ts:13736): U+FEFF is in it, U+0085 is not.

#[test]
fn zut_ascii_blanks_are_space() {
    assert!(is_js_space(' '));
    assert!(is_js_space('\t'));
    assert!(is_js_space('\n'));
}

#[test]
fn zut_byte_order_mark_is_space() {
    assert!(is_js_space('\u{feff}'));
}

#[test]
fn zut_next_line_is_not_space() {
    assert!(!is_js_space('\u{85}'));
}

#[test]
fn zut_letters_are_not_space() {
    assert!(!is_js_space('a'));
}
