//! `keyword_at`: whether the token at an index of a token list is the given keyword.
//! No sibling tests file: a one-line predicate, tested through `pattern_regions`' callers' tests.

use super::{token_in, RustToken, TokenKind};

/// True when `items[at]` is a keyword token written as `word`.
pub(super) fn keyword_at(source: &str, items: &[RustToken], at: usize, word: &str) -> bool {
    items
        .get(at)
        .is_some_and(|token| token.kind == TokenKind::Keyword)
        && token_in(source, items, at, &[word])
}
