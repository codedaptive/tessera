//! `TokenKind`: what a Rust token is, as far as reading calls out of a token tree needs to know.

/// The kind of one lexed token. `Open` and `Close` come from the lexer only; grouping turns each `Open` and its
/// tokens up to the matching `Close` into one `Group`. The byte in `Open` and `Group` is the opening delimiter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    /// A name, raw names (`r#type`) and `union`/`macro_rules` included.
    Ident,
    /// The name `matches` at an invocation (`matches!`) that names the source's own `macro_rules! matches` in
    /// scope, not std's (`mark_shadowed_matches` has the scope rule). Set after lexing; the lexer gives `Ident`.
    ShadowedMacro,
    /// A strict keyword (`fn`, `let`, `self`, `await`, ...).
    Keyword,
    /// A string, raw or byte string, char, number, `true` or `false`.
    Literal,
    /// `'a`, a lifetime or a loop label.
    Lifetime,
    /// `$name`, a `macro_rules!` metavariable (`$crate` included).
    Meta,
    /// An operator or separator, multi-character ones (`::`, `=>`, `==`, `||`) as one token.
    Punct,
    Open(u8),
    Close,
    Group(u8),
}
