//! `is_fn_trait_type`: whether a call-shaped `Fn(..)` is the trait sugar written as a type.

use super::{opens_generic, token_is, unclosed_angle, RustToken, TokenKind, PATH_KEYWORDS};

/// `Fn(u8) -> u8` and its kin take the shape of a call but name a trait where a type is written.
const FN_TRAITS: &[&str] = &["Fn", "FnMut", "FnOnce"];
/// Tokens a type always follows: `dyn Fn(..)`, `impl Fn(..)`, `-> Fn(..)`. A `:`, a `+`, a `<` and a `,` make a
/// type position only in the cases `type_position` and `is_fn_trait_type` describe; a `&` never does.
const BEFORE_TYPE: &[&str] = &["dyn", "impl", "->"];

/// True when the path `name`, whose first token is `items[at]`, ends in `Fn`, `FnMut` or `FnOnce` and stands where
/// a type is written (`type_position`), or right after a `+` of a bound list whose first bound does (`dyn A +
/// Fn(u8)`, `T: Clone + Fn()`). Elsewhere it is a call like any other path, as the kernel names it: `custom::Fn()`,
/// a bare `Fn(u8);`, `S { f: custom::Fn(1) }`, `x + custom::Fn(1)`, `&custom::Fn(1)`, `a < b, Fn(x)`.
pub(crate) fn is_fn_trait_type(source: &str, items: &[RustToken], at: usize, name: &str) -> bool {
    let last = name.rsplit_once("::").map_or(name, |(_, last)| last);
    if !FN_TRAITS.contains(&last) || at == 0 {
        return false;
    }
    if token_is(source, items.get(at - 1), "+") {
        return type_position(source, items, bound_chain_start(source, items, at - 1));
    }
    type_position(source, items, at)
}

/// Whether a type starting at `items[at]` stands in type position: right after one of `BEFORE_TYPE`, after a `<`
/// that opens generic arguments or a `,` inside them (`x: HashMap<K, Fn(u8)>`), or after a bound colon
/// (`bound_colon`).
fn type_position(source: &str, items: &[RustToken], at: usize) -> bool {
    let Some(previous) = at.checked_sub(1) else {
        return false;
    };
    let is = |text: &str| token_is(source, items.get(previous), text);
    BEFORE_TYPE.iter().any(|text| is(text))
        || (is("<") && opens_generic(source, items, previous))
        || (is(",")
            && unclosed_angle(source, &items[..previous])
                .is_some_and(|open| opens_generic(source, items, open)))
        || (is(":") && bound_colon(source, items, previous))
}

/// Whether the `:` at `items[colon]` starts a bound: it follows a name (a path) written right after `where`, after a
/// `,` of a where clause (a `where` before it with no `;` or `{ .. }` between), or after a `<` or a `,` inside an
/// unclosed `<` (`fn f<T: Fn()>`, `<A, F: Fn()>`). Any other `:` (a struct-literal field, a `let` or parameter
/// ascription, where a bare `Fn(..)` is no type in edition 2021) is not.
fn bound_colon(source: &str, items: &[RustToken], colon: usize) -> bool {
    let mut name = colon;
    while name > 0
        && (is_segment(source, &items[name - 1]) || token_is(source, items.get(name - 1), "::"))
    {
        name -= 1;
    }
    let Some(before) = name.checked_sub(1).filter(|_| name < colon) else {
        return false;
    };
    let is = |index: usize, text: &str| token_is(source, items.get(index), text);
    let in_where_clause = || {
        (0..before)
            .rev()
            .find(|&index| {
                is(index, "where") || is(index, ";") || items[index].kind == TokenKind::Group(b'{')
            })
            .is_some_and(|index| is(index, "where"))
    };
    is(before, "where")
        || is(before, "<")
        || (is(before, ",")
            && (in_where_clause() || unclosed_angle(source, &items[..before]).is_some()))
}

/// The first token of the bound list that the `+` at `items[plus]` continues: back over `Bound +` links, each bound a
/// path (with `::` and generic arguments), a lifetime, or a `?`-marked name (`?Sized`).
fn bound_chain_start(source: &str, items: &[RustToken], plus: usize) -> usize {
    let mut plus = plus;
    loop {
        let start = bound_start(source, items, plus);
        match start.checked_sub(1) {
            Some(previous) if start < plus && token_is(source, items.get(previous), "+") => {
                plus = previous
            }
            _ => return start,
        }
    }
}

/// The first token of the bound that ends right before `items[end]`; `end` itself when no bound is written there.
fn bound_start(source: &str, items: &[RustToken], end: usize) -> usize {
    let mut start = end;
    while let Some(previous) = start.checked_sub(1) {
        let token = &items[previous];
        start = if is_segment(source, token)
            || token.kind == TokenKind::Lifetime
            || ["::", "?"]
                .iter()
                .any(|text| token_is(source, Some(token), text))
        {
            previous
        } else if [">", ">>"]
            .iter()
            .any(|text| token_is(source, Some(token), text))
        {
            match unclosed_angle(source, &items[..previous]) {
                Some(open) => open,
                None => return start,
            }
        } else {
            return start;
        };
    }
    start
}

fn is_segment(source: &str, token: &RustToken) -> bool {
    token.kind == TokenKind::Ident
        || (token.kind == TokenKind::Keyword
            && PATH_KEYWORDS.contains(&&source[token.start..token.end]))
}
