use super::closes_list::closes_list;

// The list's close of 4fdda779 name-matcher.ts:14066 with the return type of :13794: `\)\s*`, an optional
// `:(?:[^=;{}()\n]|PARAM_BRACE)*`, then `=>` or `{`.

#[test]
fn body_or_arrow_after_the_close() {
    assert!(closes_list(") {", 0));
    assert!(closes_list(") => 1", 0));
}

#[test]
fn return_type_holding_an_object_type() {
    // name-matcher.ts:13781-13782: `delta(…): { removed: T[]; added: T[] } {`.
    assert!(closes_list("): { removed: T[] } {", 0));
}

#[test]
fn return_type_stays_on_its_line() {
    // name-matcher.ts:13779-13780: never a ternary's `: data.slice()` on the line below.
    assert!(!closes_list("): T\n{", 0));
}

#[test]
fn no_body_after_the_close() {
    assert!(!closes_list(");", 0));
}

#[test]
fn no_close_at_the_offset() {
    assert!(!closes_list("x) {", 0));
}
