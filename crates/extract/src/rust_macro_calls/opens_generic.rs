//! `opens_generic`: whether a `<` opens generic arguments rather than comparing or shifting.

use super::{token_is, RustToken, TokenKind};

/// Tokens a type follows. A name right after one of them is a type, so a `<` after that name opens its generic
/// arguments: `as Vec<u8>`, `dyn Fn<..>`, `x: HashMap<K, V>`, `Vec<Vec<u8>>`, `std::vec::Vec<u8>`.
const BEFORE_TYPE: &[&str] = &["as", "dyn", "impl", ":", "->", "&", "+", "<", "::"];

/// True when the `<` or `<<` at `items[at]` opens generic arguments: right after `::` (a turbofish, `f::<A, B>`), or
/// right after a name that itself follows `as` or another of `BEFORE_TYPE`. Anywhere else it is a comparison or a
/// shift (`a < b`, `a << g()`).
pub(crate) fn opens_generic(source: &str, items: &[RustToken], at: usize) -> bool {
    let before = |back: usize| at.checked_sub(back).and_then(|index| items.get(index));
    if token_is(source, before(1), "::") {
        return true;
    }
    let after_name = before(1).is_some_and(|token| token.kind == TokenKind::Ident);
    after_name
        && BEFORE_TYPE
            .iter()
            .any(|text| token_is(source, before(2), text))
}
