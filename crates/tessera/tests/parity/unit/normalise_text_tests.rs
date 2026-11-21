//! The normaliser's `\R` literals: every match of the regex becomes the token, taken literally.
use crate::normalise_text::normalise_text;

#[test]
fn zut_row_22_regex_mappings_replace_all_matches_with_literal_tokens() {
    let cases = [
        ("all matches", "a b12 b3", "X", "a X X\n"),
        ("literal token", "b12 b3", "$1", "$1 $1\n"),
        ("no match", "a b", "X", "a b\n"),
    ];
    let mut failures = Vec::new();
    for (name, input, token, expected) in cases {
        let got = normalise_text(input, &[(r"\Rb[0-9]+".into(), token.into())]);
        if got != expected {
            failures.push((name, got, expected));
        }
    }
    assert_eq!(failures, vec![]);
}
