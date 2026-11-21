//! `closure_parameters`: the closure parameter lists of one token list, where no call is written.
//! No sibling tests file: it is a part of `pattern_regions`, tested through the calls the reader reads
//! (`read_macro_calls_tests::pattern_positions_are_not_calls`), as the zone tests through its interface.

use std::ops::Range;

use super::{token_in, RustToken, TokenKind, PATH_KEYWORDS};

/// The parameter lists of the closures written in `items`: a `|` that does not follow an operand
/// (`follows_operand`) opens a list, which ends at the next `|`. `||` is one token, an empty list. A closure
/// parameter list holds no `=>`, so a `|` whose list would reach a `=>`, or that finds no closing `|`, opens none
/// (a match arm's leading or-bar, `| A => f(a), | B => g()`), and the scan goes on from the next token. Scans left
/// to right, so a list's closing `|` is never read as opening another.
pub(super) fn closure_parameters(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    let mut regions = Vec::new();
    let mut at = 0;
    while at < items.len() {
        if token_in(source, items, at, &["|"]) && !follows_operand(source, items, at) {
            let close = (at + 1..items.len())
                .find(|&index| token_in(source, items, index, &["|", "=>"]))
                .filter(|&index| token_in(source, items, index, &["|"]));
            if let Some(close) = close {
                regions.push(at + 1..close);
                at = close;
            }
        }
        at += 1;
    }
    regions
}

/// Whether the token before `items[at]` ends an operand, so a `|` there is a bitwise or: a name, literal, group,
/// metavariable, path keyword (`self`, `Self`, `super`, `crate`), `await` (`x.await | y`) or `?`.
fn follows_operand(source: &str, items: &[RustToken], at: usize) -> bool {
    let Some(previous) = at.checked_sub(1) else {
        return false;
    };
    match items[previous].kind {
        TokenKind::Ident | TokenKind::Literal | TokenKind::Meta | TokenKind::Group(_) => true,
        TokenKind::Keyword => {
            token_in(source, items, previous, PATH_KEYWORDS)
                || token_in(source, items, previous, &["await"])
        }
        _ => token_in(source, items, previous, &["?"]),
    }
}
