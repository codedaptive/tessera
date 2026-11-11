//! `FtsToken`: one token of a text as FTS5's `unicode61` tokenizer emits it.

/// A token: its folded text and the byte span of the original text it came from. Its position (FTS5's offset, the
/// one phrase adjacency counts) is its index in the list `fts_tokens` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FtsToken {
    /// The token as FTS5 indexes it: lower case, diacritics removed.
    pub text: String,
    /// Byte offset of the token's first character in the text.
    pub start: usize,
    /// Byte offset just past the token's last character (a trailing combining mark included).
    pub end: usize,
}
