//! `ends_statement`: the end test of the fork's `statementsShape` (pascal-preparse.ts:769-771), with
//! `STATEMENT_CONTINUES` (:109-112).

use super::is_ident_start::is_ident_start;

/// Words a statement can't end with: a branch ending in one holds a statement's head or a part of an expression.
pub(crate) const STATEMENT_CONTINUES: &[&str] = &[
    "then", "do", "else", "of", "and", "or", "xor", "not", "div", "mod", "shl", "shr", "in", "is", "as", "to",
    "downto", "until", "goto", "on",
];

/// Whether a branch whose last token is `last` (a word lowercased, `0` for a number, else the token's text) ends where
/// a statement can: after `;`, `)`, `]`, `^`, a string, a number, or a word that continues no statement.
pub(crate) fn ends_statement(last: &str) -> bool {
    matches!(last, ";" | ")" | "]" | "^" | "'" | "0")
        || (last.encode_utf16().next().is_some_and(is_ident_start) && !STATEMENT_CONTINUES.contains(&last))
}
