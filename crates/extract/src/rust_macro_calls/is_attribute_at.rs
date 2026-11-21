//! `is_attribute_at`: whether a bracket group is an attribute's, `#[..]` or `#![..]`.

use super::{token_is, RustToken, TokenKind};

/// True when `items[at]` is a `[..]` group written right after `#` or `#!`. An attribute names no call:
/// `#[cfg(test)]` is not a call to `cfg`.
pub(crate) fn is_attribute_at(source: &str, items: &[RustToken], at: usize) -> bool {
    let before = |back: usize| at.checked_sub(back).and_then(|index| items.get(index));
    items[at].kind == TokenKind::Group(b'[')
        && (token_is(source, before(1), "#")
            || (token_is(source, before(1), "!") && token_is(source, before(2), "#")))
}
