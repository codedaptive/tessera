//! `pattern_regions`: which tokens of one token list are pattern text, where no call is written.

use super::{token_is, RustToken, TokenKind};

/// For each token of `items` (one group's direct children), whether it lies in a pattern:
/// - a match arm's pattern: from an arm start (the list start, right after a `,` or `;`, or right after a block arm
///   body `=> { .. }` written without a comma) up to the arm's `=>`,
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
    let after_block_arm =
        |at: usize| at >= 2 && items[at - 1].kind == TokenKind::Group(b'{') && is(at - 2, &["=>"]);
    let arm_starts =
        (0..items.len()).filter(|&at| at == 0 || is(at - 1, &[",", ";"]) || after_block_arm(at));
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
