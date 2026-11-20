//! `skip_generic`: the tokens of a turbofish's type arguments, skipped.

use super::RustToken;

/// The index just past the `>` closing the `<` at `items[open]`. The brackets nest, `>>` closes two, and a `->`
/// closes none (`::<fn() -> u8>`), as the kernel's strip_turbofish reads them. Unclosed: the end of `items`.
pub(crate) fn skip_generic(source: &str, items: &[RustToken], open: usize) -> usize {
    let mut depth = 0;
    for (index, token) in items.iter().enumerate().skip(open) {
        depth += match &source[token.start..token.end] {
            "<" => 1,
            "<<" => 2,
            ">" => -1,
            ">>" => -2,
            _ => 0,
        };
        if depth <= 0 {
            return index + 1;
        }
    }
    items.len()
}
