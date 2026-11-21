//! Tests for `mark_shadowed_matches`.

use super::{lex_rust_tokens, mark_shadowed_matches, TokenKind};

/// The kind of each `matches` token in `source` after marking.
fn matches_kinds(source: &str) -> Vec<TokenKind> {
    let mut tokens = lex_rust_tokens(source);
    mark_shadowed_matches(source, &mut tokens);
    tokens
        .into_iter()
        .filter(|token| &source[token.start..token.end] == "matches")
        .map(|token| token.kind)
        .collect()
}

#[test]
fn a_local_definition_marks_every_invocation_but_not_the_definition() {
    assert_eq!(
        matches_kinds("matches!(a); macro_rules! matches { () => {} } matches!(b)"),
        [
            TokenKind::ShadowedMacro,
            TokenKind::Ident,
            TokenKind::ShadowedMacro
        ]
    );
}

#[test]
fn without_a_local_definition_nothing_is_marked() {
    assert_eq!(
        matches_kinds("// macro_rules! matches {}\n\"macro_rules! matches\"; matches!(a)"),
        [TokenKind::Ident]
    );
}
