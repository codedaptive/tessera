//! `is_fn_trait_type`: whether a call-shaped `Fn(..)` is the trait sugar written as a type.

use super::{opens_generic, token_is, RustToken};

/// `Fn(u8) -> u8` and its kin take the shape of a call but name a trait where a type is written.
const FN_TRAITS: &[&str] = &["Fn", "FnMut", "FnOnce"];
/// Tokens a type follows: `dyn Fn(..)`, `impl Fn(..)`, `x: Fn(..)`, `A + Fn(..)`, `-> Fn(..)`, `&Fn(..)`. A `<`
/// counts too, when it opens generic arguments (`x: Box<Fn(u8)>`).
const BEFORE_TYPE: &[&str] = &["dyn", "impl", ":", "+", "->", "&"];

/// True when the path `name` heading `items[at]` ends in `Fn`, `FnMut` or `FnOnce` and stands where a type is
/// written: right after one of `BEFORE_TYPE`, right after a `<` that opens generic arguments, or after a `,` inside
/// them (`x: Box<A, Fn(u8)>`). Elsewhere it is a call like any other path (`custom::Fn()`, a bare `Fn(u8);`,
/// `a < b, Fn(x)`), as the kernel names it.
pub(crate) fn is_fn_trait_type(source: &str, items: &[RustToken], at: usize, name: &str) -> bool {
    let last = name.rsplit_once("::").map_or(name, |(_, last)| last);
    if !FN_TRAITS.contains(&last) || at == 0 {
        return false;
    }
    let previous = items.get(at - 1);
    BEFORE_TYPE
        .iter()
        .any(|text| token_is(source, previous, text))
        || (token_is(source, previous, "<") && opens_generic(source, items, at - 1))
        || (token_is(source, previous, ",") && inside_generic(source, &items[..at]))
}

/// Whether generic arguments opened before the end of `before` are still open. Only a `<` that `opens_generic`
/// counts, so a comparison (`a < b, Fn(x)`) opens nothing.
fn inside_generic(source: &str, before: &[RustToken]) -> bool {
    let mut closes = 0;
    for at in (0..before.len()).rev() {
        let opened = match &source[before[at].start..before[at].end] {
            ">" => {
                closes += 1;
                continue;
            }
            ">>" => {
                closes += 2;
                continue;
            }
            "<" if opens_generic(source, before, at) => 1,
            "<<" if opens_generic(source, before, at) => 2,
            _ => continue,
        };
        if opened > closes {
            return true;
        }
        closes -= opened;
    }
    false
}
