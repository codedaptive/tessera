//! `first_word`: how the fork's `statementsShape` reads a branch's first word (pascal-preparse.ts:730-733), with
//! `STATEMENT_KEYWORDS` (:100-102) and `TYPE_KEYWORDS` (:104-107).

use super::ends_statement::STATEMENT_CONTINUES;

/// Words that start a statement, for telling a conditional's branch holds statements rather than a type.
const STATEMENT_KEYWORDS: &[&str] =
    &["begin", "if", "while", "for", "repeat", "case", "try", "with", "raise", "inherited", "goto", "asm"];

/// Words a type can start with, so a name before `(` that is one of them starts no call.
const TYPE_KEYWORDS: &[&str] = &[
    "procedure", "function", "reference", "class", "record", "object", "interface", "array", "set", "file", "packed",
    "string", "type", "const", "var", "out",
];

/// What a branch's first word starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FirstWord {
    /// A statement's keyword.
    Statement,
    /// A name, which a call, an assignment or a lone statement can start with.
    Name,
    /// A type's keyword, a word that continues a statement, or `end`.
    Neither,
}

/// What the lowercased `word`, first in a branch, starts.
pub(crate) fn first_word(word: &str) -> FirstWord {
    if STATEMENT_KEYWORDS.contains(&word) {
        FirstWord::Statement
    } else if !TYPE_KEYWORDS.contains(&word) && !STATEMENT_CONTINUES.contains(&word) && word != "end" {
        FirstWord::Name
    } else {
        FirstWord::Neither
    }
}
