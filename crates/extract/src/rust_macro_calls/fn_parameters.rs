//! `fn_parameters`: the parameter groups of the fn definitions in one token list, where no call is written.
//! No sibling tests file: it is a part of `pattern_regions`, tested through the calls the reader reads
//! (`read_macro_calls_tests::pattern_positions_are_not_calls`), as the zone tests through its interface.

use std::ops::Range;

use super::{keyword_at, skip_generic, token_in, RustToken, TokenKind};

/// The `( .. )` group right after `fn <name>` (a name or a metavariable, `fn $name(..)`) and any `<..>` generics,
/// each as a one-token range. A `fn` with no name after it (the pointer type `fn(u8)`) has none. The generics are
/// passed over with `skip_generic`; the const-block calls it collects go to a scratch list and are dropped, since
/// this function only marks where patterns are.
pub(super) fn fn_parameters(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| {
            keyword_at(source, items, at, "fn")
                && items
                    .get(at + 1)
                    .is_some_and(|name| matches!(name.kind, TokenKind::Ident | TokenKind::Meta))
        })
        .map(|at| {
            if token_in(source, items, at + 2, &["<"]) {
                skip_generic(source, items, at + 2, &mut Vec::new())
            } else {
                at + 2
            }
        })
        .filter(|&open| {
            items
                .get(open)
                .is_some_and(|group| group.kind == TokenKind::Group(b'('))
        })
        .map(|open| open..open + 1)
        .collect()
}
