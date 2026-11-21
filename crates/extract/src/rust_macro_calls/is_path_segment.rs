//! `is_path_segment`: whether a token can be one segment of a Rust path.

use super::{RustToken, TokenKind, PATH_KEYWORDS};

/// True for a name, or for a keyword that reads as a path segment (`self`, `Self`, `super`, `crate`).
pub(crate) fn is_path_segment(source: &str, token: &RustToken) -> bool {
    token.kind == TokenKind::Ident
        || (token.kind == TokenKind::Keyword
            && PATH_KEYWORDS.contains(&&source[token.start..token.end]))
}
