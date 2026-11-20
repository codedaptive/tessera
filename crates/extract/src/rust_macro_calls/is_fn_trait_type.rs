//! `is_fn_trait_type`: whether a call-shaped `Fn(..)` is the trait sugar written as a type.

use super::{token_is, RustToken};

/// `Fn(u8) -> u8` and its kin take the shape of a call but name a trait where a type is written.
const FN_TRAITS: &[&str] = &["Fn", "FnMut", "FnOnce"];
/// Tokens a type follows: `dyn Fn(..)`, `impl Fn(..)`, `x: Fn(..)`, `A + Fn(..)`, `<Fn(..)>`, `-> Fn(..)`,
/// `&Fn(..)`.
const BEFORE_TYPE: &[&str] = &["dyn", "impl", ":", "+", "<", "->", "&"];

/// True when the path `name` heading `items[at]` ends in `Fn`, `FnMut` or `FnOnce` and stands where a type is
/// written: right after one of `BEFORE_TYPE`, or after a `,` inside a `<...>` (`Box<A, Fn(u8)>`). Elsewhere it is a
/// call like any other path (`custom::Fn()`, a bare `Fn(u8);`), as the kernel names it.
pub(crate) fn is_fn_trait_type(source: &str, items: &[RustToken], at: usize, name: &str) -> bool {
    let last = name.rsplit_once("::").map_or(name, |(_, last)| last);
    if !FN_TRAITS.contains(&last) || at == 0 {
        return false;
    }
    let previous = items.get(at - 1);
    BEFORE_TYPE
        .iter()
        .any(|text| token_is(source, previous, text))
        || (token_is(source, previous, ",") && inside_generic(source, &items[..at]))
}

/// Whether an `<` before the end of `before` is still open.
fn inside_generic(source: &str, before: &[RustToken]) -> bool {
    let mut closes = 0;
    for token in before.iter().rev() {
        match &source[token.start..token.end] {
            ">" => closes += 1,
            ">>" => closes += 2,
            "<" if closes == 0 => return true,
            "<" => closes -= 1,
            _ => {}
        }
    }
    false
}
