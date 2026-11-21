//! `bound_chain_start`: the first bound of a `A + B + ..` bound list.

use super::{is_path_segment, token_is, unclosed_angle, RustToken, TokenKind};

/// The first token of the bound list that the `+` at `items[plus]` continues: back over `Bound +` links, each bound a
/// path (with `::` and generic arguments), a lifetime, or a `?`-marked name (`?Sized`). The `+` itself when no bound
/// is written before it.
pub(crate) fn bound_chain_start(source: &str, items: &[RustToken], plus: usize) -> usize {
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
        start = if is_path_segment(source, token)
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
