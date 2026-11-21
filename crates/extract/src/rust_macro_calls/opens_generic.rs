//! `opens_generic`: whether a `<` opens generic arguments rather than comparing or shifting.

use super::{is_path_segment, token_is, unclosed_angle, RustToken, TokenKind};

/// Reference, pointer and trait markers written between a type's context and its name: `&`, `&&`, `*const`,
/// `*mut`, `mut`, `dyn`, `impl`.
const TYPE_MARKERS: &[&str] = &["&", "&&", "*", "const", "mut", "dyn", "impl"];

/// True when the `<` or `<<` at `items[at]` opens generic arguments: right after `::` (a turbofish, `f::<A, B>`),
/// or right after a name in type position. Walking back from that name over its `seg::` path prefix (and a leading
/// `::`), the markers in `TYPE_MARKERS` and lifetimes, the first other token is `as`, `:` or `->` (a cast, a
/// closure parameter's annotation, a return type: `x as &'a Vec<u8>`, `|a: HashMap<K, V>|`, `-> Box<u8>`), or a
/// `<` this rule opened, or a `,` inside one (`x as HashMap<K, Vec<u8>>`). There are no `+` bound links: at the
/// top level of an expression a `+` is almost always addition (a cast type takes no `+` bound; a `+` bound list
/// after `:` or `->` is not followed, an accepted limit), so `x as usize + n < len` and `impl A + B<u8>` compare. Anywhere else the
/// `<` compares or shifts: `a < b`, `&a < &b`, `Self::MAX < x`, `dyn Tr < u8`, `a << g()`. Iterative, so a long
/// run of `<` costs no stack.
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
            "as" | ":" | "->" => return true,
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
/// leading `::`, `TYPE_MARKERS` and lifetimes.
fn type_start(source: &str, items: &[RustToken], name: usize) -> usize {
    let is = |index: usize, text: &str| token_is(source, items.get(index), text);
    let mut start = name;
    while let Some(previous) = start.checked_sub(1) {
        start = if is(previous, "::")
            && previous > 0
            && is_path_segment(source, &items[previous - 1])
        {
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
