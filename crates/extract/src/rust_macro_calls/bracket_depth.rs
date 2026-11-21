//! `bracket_depth`: how deep the brackets of a flat token list nest, counted without building a tree.

use super::{RustToken, TokenKind};

/// The deepest nesting of `(`, `[` and `{` in `tokens`, in one iterative pass. A stray close never takes the count
/// below zero, as grouping drops it.
pub(crate) fn bracket_depth(tokens: &[RustToken]) -> usize {
    let mut depth = 0usize;
    let mut deepest = 0;
    for token in tokens {
        match token.kind {
            TokenKind::Open(_) => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            TokenKind::Close => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}
