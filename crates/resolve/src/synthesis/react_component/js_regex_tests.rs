use super::js_regex::js_regex;

// The fork's patterns run in JavaScript (4fdda779 frameworks/react.ts, e.g. :630, :1650): `\s` holds U+FEFF and not
// U+0085, `\w` and `\b` are ASCII.

#[test]
fn space_class_is_javascripts() {
    let space = js_regex(r"^\s+$").unwrap();
    assert!(space.is_match("\u{feff} \t"));
    assert!(!space.is_match("\u{85}"));
}

#[test]
fn word_class_is_ascii() {
    let word = js_regex(r"^\w+$").unwrap();
    assert!(word.is_match("a_1"));
    assert!(!word.is_match("\u{e9}"));
}

#[test]
fn word_boundary_is_ascii() {
    // `é` is no word char in JavaScript, so a boundary sits between it and `x`.
    assert!(js_regex(r"\bx\b").unwrap().is_match("\u{e9}x"));
}
