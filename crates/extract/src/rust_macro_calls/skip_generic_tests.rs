//! Tests for `skip_generic`.

use super::{group_rust_tokens, lex_rust_tokens, skip_generic};

/// The text left after skipping the generic that opens at the first `<`.
fn after_generic(source: &str) -> String {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let open = tree
        .iter()
        .position(|token| &source[token.start..token.end] == "<")
        .expect("an opening <");
    tree[skip_generic(source, &tree, open)..]
        .iter()
        .map(|token| &source[token.start..token.end])
        .collect()
}

#[test]
fn skips_to_the_matching_close_through_nesting() {
    assert_eq!(after_generic("::<u8>::f"), "::f");
    assert_eq!(after_generic("::<Vec<u8>>::f"), "::f");
    assert_eq!(after_generic("::<Vec<Vec<u8>> >::f"), "::f");
}

#[test]
fn an_arrow_closes_nothing() {
    assert_eq!(after_generic("::<fn() -> u8>(x)"), "(x)");
}

#[test]
fn an_unclosed_generic_runs_to_the_end() {
    assert_eq!(after_generic("::<u8 f"), "");
}
