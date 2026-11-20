//! `pattern_regions`: which tokens of one token list are pattern text, where no call is written.

use super::{token_is, RustToken, TokenKind, PATH_KEYWORDS};

/// For each token of `items` (one group's direct children), whether it lies in a pattern:
/// - a match arm's pattern: from an arm start (the list start, right after a `,` or `;`, or right after an arm body
///   that ends in a block with no comma, `after_block_arm`) up to the arm's `=>`,
///   ending early at an `if`, whose guard is code. An arm exists only when its `=>` comes before the next `,` or
///   `;`, so `f(a), g(b)` holds no pattern;
/// - a `let` pattern (`let`, `if let`, `while let`): from `let` up to the first `=` or `;`. The lexer reads `==`,
///   `=>`, `<=`, `>=` and `!=` as one token each, so none of them ends it.
///
/// A group inside a pattern is pattern too: `(Some(a), _)` names no call.
pub(crate) fn pattern_regions(source: &str, items: &[RustToken]) -> Vec<bool> {
    let mut pattern = vec![false; items.len()];
    let is = |at: usize, texts: &[&str]| {
        texts
            .iter()
            .any(|text| token_is(source, items.get(at), text))
    };
    let arm_starts = (0..items.len())
        .filter(|&at| at == 0 || is(at - 1, &[",", ";"]) || after_block_arm(source, items, at));
    for start in arm_starts {
        let Some(end) = (start..items.len()).find(|&at| is(at, &["=>", ",", ";"])) else {
            continue;
        };
        if is(end, &["=>"]) {
            let guard = (start..end)
                .find(|&at| items[at].kind == TokenKind::Keyword && is(at, &["if"]))
                .unwrap_or(end);
            pattern[start..guard].fill(true);
        }
    }
    let lets =
        (0..items.len()).filter(|&at| items[at].kind == TokenKind::Keyword && is(at, &["let"]));
    for start in lets {
        let end = (start..items.len())
            .find(|&at| is(at, &["=", ";"]))
            .unwrap_or(items.len());
        pattern[start..end].fill(true);
    }
    pattern
}

/// Whether an arm starts at `items[at]` right after a `{ .. }` block that ends the previous arm's body without a
/// comma: `A => {} B(x)`, `A => if c { 1 } else { 2 } B(x)`, `A => match w { .. } B(x)`. A `=>` must come before the
/// block with no `,` or `;` between them, and `items[at]` must start a pattern (a name other than `else`, `_`
/// included; a path keyword `self`, `Self`, `super`, `crate` or `$crate`; `ref` or `mut`; a literal; a `(` or `[`
/// group; `&`, `|` or `::`; `as` is a keyword, never a name), so `{ 1 } else` and `{ x }.m()` start nothing.
fn after_block_arm(source: &str, items: &[RustToken], at: usize) -> bool {
    let is = |index: usize, texts: &[&str]| {
        texts
            .iter()
            .any(|text| token_is(source, items.get(index), text))
    };
    let Some(block) = at.checked_sub(1) else {
        return false;
    };
    let starts_pattern = match items[at].kind {
        TokenKind::Ident => !is(at, &["else"]),
        TokenKind::Keyword => is(at, PATH_KEYWORDS) || is(at, &["ref", "mut"]),
        TokenKind::Meta => is(at, &["$crate"]),
        TokenKind::Literal | TokenKind::Group(b'(') | TokenKind::Group(b'[') => true,
        _ => is(at, &["&", "&&", "|", "::"]),
    };
    starts_pattern
        && items[block].kind == TokenKind::Group(b'{')
        && (0..block)
            .rev()
            .find(|&index| is(index, &["=>", ",", ";"]))
            .is_some_and(|index| is(index, &["=>"]))
}
