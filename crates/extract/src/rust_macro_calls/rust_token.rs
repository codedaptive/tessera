//! `RustToken`: one token of Rust source, or one bracketed group of them.

use super::TokenKind;

/// A token spanning `start..end` bytes of the source. A closed `Group` spans its delimiters and holds the tokens
/// between them in `children`; an unclosed one spans only its opening delimiter. Every other kind has no children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RustToken {
    pub(crate) kind: TokenKind,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) children: Vec<RustToken>,
}
