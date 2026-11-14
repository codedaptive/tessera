use super::js_declares_name::js_declares_name;

// The fork's `\b(?:const|let|var)\s+NAME(?![\w$])(?!\s*[,\]}])`, 4fdda779 name-matcher.ts:13736.

#[test]
fn plain_declarations_declare() {
    assert!(js_declares_name("const Card = x", "Card"));
    assert!(js_declares_name("let Card", "Card"));
    assert!(js_declares_name("var  Card;", "Card"));
}

#[test]
fn longer_name_does_not_declare() {
    assert!(!js_declares_name("const Cards = x", "Card"));
    assert!(!js_declares_name("const Card$ = x", "Card"));
}

#[test]
fn first_of_several_names_does_not_declare() {
    assert!(!js_declares_name("let Card, other", "Card"));
}

#[test]
fn destructuring_does_not_declare() {
    assert!(!js_declares_name("const { Card } = x", "Card"));
    assert!(!js_declares_name("const [a, Card] = x", "Card"));
}

#[test]
fn keyword_inside_a_word_is_no_keyword() {
    assert!(!js_declares_name("myconst Card = 1", "Card"));
}

#[test]
fn dollar_before_the_keyword_is_a_word_boundary() {
    // `$` is not in `\w`, so `\b` holds between it and `const`.
    assert!(js_declares_name("$const Card = 1", "Card"));
}

#[test]
fn a_later_match_is_tried_after_a_refused_one() {
    assert!(js_declares_name("let Card, b; const Card = 2", "Card"));
}
