//! `token_in`: whether the token at an index of a token list is written as one of the given texts.
//! No sibling tests file: a one-line predicate, tested through `pattern_regions`' callers' tests.

use super::{token_is, RustToken};

/// True when `items[at]` exists and its text in `source` is one of `texts`.
pub(super) fn token_in(source: &str, items: &[RustToken], at: usize, texts: &[&str]) -> bool {
    texts
        .iter()
        .any(|text| token_is(source, items.get(at), text))
}
