use super::is_js_space::is_js_space;

#[test]
fn every_js_white_space_and_line_terminator_counts() {
    let listed = [
        '\u{9}', '\u{a}', '\u{b}', '\u{c}', '\u{d}', '\u{20}', '\u{a0}', '\u{1680}', '\u{2000}',
        '\u{2005}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
        '\u{feff}',
    ];
    for c in listed {
        assert!(is_js_space(c), "U+{:04X}", c as u32);
    }
}

#[test]
fn characters_outside_the_js_sets_do_not_count() {
    for c in [
        '\u{85}', '\u{8}', '\u{e}', '\u{180e}', '\u{200b}', '\u{1fff}', '\u{fffe}', 'a', '_', '\0',
    ] {
        assert!(!is_js_space(c), "U+{:04X}", c as u32);
    }
}
