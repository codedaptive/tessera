//! `opens_generic`: whether a `<` opens generic arguments rather than comparing or shifting.

use super::{token_is, RustToken, TokenKind, PATH_KEYWORDS};

/// Tokens a type is written right after: `x as Vec<u8>`, `x: Vec<u8>`, `-> Vec<u8>`, `dyn Tr<u8>`, `impl Tr<u8>`.
/// A `<` that opens generics, and a `,` inside such a `<...>`, are type positions too; they are followed in
/// `opens_generic`.
const TYPE_CONTEXTS: &[&str] = &["as", ":", "->", "dyn", "impl"];
/// Reference and pointer markers written between a type context and the type: `&`, `&&`, `*const`, `*mut`, `mut`.
const TYPE_MARKERS: &[&str] = &["&", "&&", "*", "const", "mut"];

/// True when the `<` or `<<` at `items[at]` opens generic arguments: right after `::` (a turbofish, `f::<A, B>`),
/// or right after a name in type position. Walking back from that name over its path prefix (`std::vec::Vec`, a
/// leading `::`), reference and pointer markers, lifetimes (`&'a`) and `Bound +` links (`impl A + B<u8>`), the
/// first other token must be one of `TYPE_CONTEXTS`, a `<` that itself opens generics, or a `,` inside one. Anywhere
/// else the `<` compares or shifts: `a < b`, `a + b < c`, `&a < &b`, `Self::MAX < x`, `a << g()`. Iterative, so a
/// long run of `<` costs no stack.
pub(crate) fn opens_generic(source: &str, items: &[RustToken], at: usize) -> bool {
    let mut open = at;
    loop {
        let before = |index: usize| {
            index
                .checked_sub(1)
                .and_then(|previous| items.get(previous))
        };
        if token_is(source, before(open), "::") {
            return true;
        }
        if !before(open).is_some_and(|token| token.kind == TokenKind::Ident) {
            return false;
        }
        let Some(context) = type_start(source, items, open - 1).checked_sub(1) else {
            return false;
        };
        match &source[items[context].start..items[context].end] {
            text if TYPE_CONTEXTS.contains(&text) => return true,
            "<" | "<<" => open = context,
            "," => match unclosed_angle(source, &items[..context]) {
                Some(angle) => open = angle,
                None => return false,
            },
            _ => return false,
        }
    }
}

/// The index of the first token of the type whose last name is `items[name]`: back over `seg ::` pairs and a
/// leading `::`, markers, lifetimes and `Bound +` links.
fn type_start(source: &str, items: &[RustToken], name: usize) -> usize {
    let is = |index: usize, text: &str| token_is(source, items.get(index), text);
    let segment = |index: usize| {
        items.get(index).is_some_and(|token| {
            token.kind == TokenKind::Ident
                || (token.kind == TokenKind::Keyword
                    && PATH_KEYWORDS.contains(&&source[token.start..token.end]))
        })
    };
    let mut start = name;
    while let Some(previous) = start.checked_sub(1) {
        let linked = is(previous, "::") || is(previous, "+");
        start = if linked && previous > 0 && segment(previous - 1) {
            previous - 1
        } else if is(previous, "::")
            || items[previous].kind == TokenKind::Lifetime
            || TYPE_MARKERS.iter().any(|marker| is(previous, marker))
        {
            previous
        } else {
            return start;
        };
    }
    start
}

/// The last `<` or `<<` in `before` that no later `>` closes.
fn unclosed_angle(source: &str, before: &[RustToken]) -> Option<usize> {
    let mut closes = 0usize;
    for index in (0..before.len()).rev() {
        match &source[before[index].start..before[index].end] {
            ">" => closes += 1,
            ">>" => closes += 2,
            "<" | "<<" if closes == 0 => return Some(index),
            "<" => closes -= 1,
            "<<" => closes = closes.saturating_sub(2),
            _ => {}
        }
    }
    None
}
