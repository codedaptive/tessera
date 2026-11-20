//! `token_is`: whether a token, when there is one, is written exactly as given.

use super::RustToken;

/// True when `token` exists and its text in `source` is `text`. A group's text spans its delimiters, so a group
/// never equals a punctuation or a word.
pub(crate) fn token_is(source: &str, token: Option<&RustToken>, text: &str) -> bool {
    token.is_some_and(|token| &source[token.start..token.end] == text)
}
