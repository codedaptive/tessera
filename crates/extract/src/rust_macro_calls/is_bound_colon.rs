//! `is_bound_colon`: whether a `:` starts trait bounds, where a type is written after it.

use super::{is_path_segment, token_is, unclosed_angle, RustToken, TokenKind};

/// Keywords whose name a generic parameter list follows: `fn g<T: ..>`, `struct S<T: ..>`, `trait Tr<T: ..>`.
const GENERIC_OWNERS: &[&str] = &["fn", "struct", "enum", "union", "trait", "type"];

/// True when the `:` at `items[colon]` follows a bounded name N and starts its bounds. N is a path, possibly with
/// generic arguments (`Vec<T>`) and a `for<..>` head (`for<'a> F`); the token before N must be:
/// - `where`, or a `,` of a where clause (a `where` before it with no `;` or `{ .. }` between them);
/// - `trait` or `type`: a supertrait (`trait Tr: Fn(u8)`) or an associated type bound (`type Cb: Fn(u8);`);
/// - a `<` that opens a generic parameter list, or a `,` inside one (`fn g<T: Fn()>`, `impl<A, F: Fn()>`).
///
/// Any other `:` is no bound: a struct-literal field (`S { f: custom::Fn(1) }`), or a `let`, parameter or field
/// ascription, where the reader follows edition 2021 and a bare `Fn(..)` without `dyn` is no type.
pub(crate) fn is_bound_colon(source: &str, items: &[RustToken], colon: usize) -> bool {
    let Some(before) = bounded_name_start(source, items, colon).checked_sub(1) else {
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
        || is(before, "trait")
        || is(before, "type")
        || (is(before, "<") && opens_parameter_list(source, items, before))
        || (is(before, ",")
            && (in_where_clause()
                || unclosed_angle(source, &items[..before])
                    .is_some_and(|open| opens_parameter_list(source, items, open))))
}

/// The index of the first token of the name bounded by the `:` at `items[colon]`: back over path segments, `::`,
/// balanced `<..>` arguments and a `for<..>` head. `colon` itself when no name is written there.
fn bounded_name_start(source: &str, items: &[RustToken], colon: usize) -> usize {
    let mut start = colon;
    while let Some(previous) = start.checked_sub(1) {
        let token = &items[previous];
        start = if is_path_segment(source, token) || token_is(source, Some(token), "::") {
            previous
        } else if [">", ">>"]
            .iter()
            .any(|text| token_is(source, Some(token), text))
        {
            let Some(open) = unclosed_angle(source, &items[..previous]) else {
                return start;
            };
            match open.checked_sub(1) {
                Some(head) if token_is(source, items.get(head), "for") => head,
                _ => open,
            }
        } else {
            return start;
        };
    }
    start
}

/// Whether the `<` at `items[open]` opens a generic parameter list: at the start of the list, right after `impl`,
/// or right after the name that follows one of `GENERIC_OWNERS`. A comparison `<` (`a: x < y, ..`) opens none.
fn opens_parameter_list(source: &str, items: &[RustToken], open: usize) -> bool {
    let Some(previous) = open.checked_sub(1) else {
        return true;
    };
    let owner = previous.checked_sub(1).and_then(|index| items.get(index));
    token_is(source, items.get(previous), "impl")
        || (items[previous].kind == TokenKind::Ident
            && GENERIC_OWNERS
                .iter()
                .any(|text| token_is(source, owner, text)))
}
