//! `read_macro_calls`: the calls written in one macro token tree, as (head byte, kernel name) pairs.

use super::{is_attribute_at, read_call_chain, token_is, RustToken, TokenKind, PATH_KEYWORDS};

/// A name right after one of these is being defined, not called: `fn helper(x: u8)`, `struct Helper(u8)`.
const DEFINITION_KEYWORDS: &[&str] = &[
    "fn", "struct", "enum", "union", "trait", "mod", "type", "impl",
];

/// Adds to `out` every call in `items`, at any depth of its groups, each at its head's byte. Attributes and the
/// names of definitions are skipped; macros nested in the tree are not calls, but their token trees are read.
/// Stops when the thread's stack runs low (`::kernel::stack`), whose guard then discards the whole reading.
pub(crate) fn read_macro_calls(source: &str, items: &[RustToken], out: &mut Vec<(usize, String)>) {
    if ::kernel::stack::exhausted() {
        return;
    }
    let mut at = 0;
    while at < items.len() {
        let token = &items[at];
        let previous = at.checked_sub(1).and_then(|index| items.get(index));
        let after_previous =
            |texts: &[&str]| texts.iter().any(|text| token_is(source, previous, text));
        let starts_path = || PATH_KEYWORDS.contains(&&source[token.start..token.end]);
        at = match token.kind {
            // A token right after `.` or `::` belongs to a chain or path a chain could not read (`<T as Tr>::f`).
            _ if after_previous(&[".", "::"]) => at + 1,
            TokenKind::Group(_) if is_attribute_at(source, items, at) => at + 1,
            TokenKind::Ident if after_previous(DEFINITION_KEYWORDS) => at + 1,
            TokenKind::Keyword if !starts_path() => at + 1,
            TokenKind::Ident
            | TokenKind::Keyword
            | TokenKind::Meta
            | TokenKind::Literal
            | TokenKind::Group(_) => read_call_chain(source, items, at, out),
            _ => at + 1,
        };
    }
}
