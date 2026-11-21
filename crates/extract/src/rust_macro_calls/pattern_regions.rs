//! `pattern_regions`: which tokens of one token list are pattern text, where no call is written.

use std::ops::Range;

use super::{token_is, RustToken, TokenKind, PATH_KEYWORDS};

/// For each token of `items` (one group's direct children), whether it lies in a pattern. Five positions hold one:
/// - a match arm's pattern: from an arm start (the list start, right after a `,` or `;`, or right after an arm body
///   that ends in a block with no comma, `after_block_arm`) up to the first of the arm's `=>`, a guard `if`, or a
///   `=`. An arm exists only when its `=>` comes before the next `,` or `;`, so `f(a), g(b)` holds no pattern. The
///   lexer reads `==`, `=>`, `<=`, `>=`, `!=` and `..=` as one token each, so a lone `=` cannot occur in a match
///   pattern: it ends only a `select!` arm's pattern (`v = rx.recv() => g(v)`), whose future after it is code;
/// - a `let` pattern (`let`, `if let`, `while let`): from `let` up to the first `=` or `;`;
/// - a `for` binding: after a `for` not followed by `<`, the tokens up to an `in` that comes before any `{ .. }`
///   group or `;`. With none (`impl Tr for S { .. }`, `for<'a>`) there is no binding;
/// - closure parameters: a `|` that does not follow an operand (`follows_operand`) opens the list, which ends at the
///   next `|`. `||` is one token, an empty list;
/// - fn parameters: the first `( .. )` group after `fn <name>` (a name or a metavariable, `fn $name(..)`), past any
///   `<..>` generics. A `fn` with no name after
///   it (the pointer type `fn(u8)`) has none.
///
/// A group inside a pattern is pattern too: `(Some(a), _)` names no call. Accepted limits: a `for` binding written
/// with a struct pattern (`for S { f: Wrap(x) } in v()`) is not seen, since its `{ .. }` ends the search; a call
/// written in a fn parameter's type (an array length) is not read.
pub(crate) fn pattern_regions(source: &str, items: &[RustToken]) -> Vec<bool> {
    let mut pattern = vec![false; items.len()];
    [
        arm_patterns,
        let_patterns,
        for_bindings,
        closure_parameters,
        fn_parameters,
    ]
    .into_iter()
    .flat_map(|regions| regions(source, items))
    .for_each(|region| pattern[region].fill(true));
    pattern
}

fn is(source: &str, items: &[RustToken], at: usize, texts: &[&str]) -> bool {
    texts
        .iter()
        .any(|text| token_is(source, items.get(at), text))
}

fn is_keyword(source: &str, items: &[RustToken], at: usize, word: &str) -> bool {
    items
        .get(at)
        .is_some_and(|token| token.kind == TokenKind::Keyword)
        && is(source, items, at, &[word])
}

fn arm_patterns(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| {
            at == 0 || is(source, items, at - 1, &[",", ";"]) || after_block_arm(source, items, at)
        })
        .filter_map(|start| {
            let end = (start..items.len()).find(|&at| is(source, items, at, &["=>", ",", ";"]))?;
            is(source, items, end, &["=>"]).then(|| {
                let stop = (start..end)
                    .find(|&at| {
                        is_keyword(source, items, at, "if") || is(source, items, at, &["="])
                    })
                    .unwrap_or(end);
                start..stop
            })
        })
        .collect()
}

fn let_patterns(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| is_keyword(source, items, at, "let"))
        .map(|start| {
            let end = (start..items.len())
                .find(|&at| is(source, items, at, &["=", ";"]))
                .unwrap_or(items.len());
            start..end
        })
        .collect()
}

fn for_bindings(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| is_keyword(source, items, at, "for") && !is(source, items, at + 1, &["<"]))
        .filter_map(|start| {
            let end = (start + 1..items.len()).find(|&at| {
                is_keyword(source, items, at, "in")
                    || items[at].kind == TokenKind::Group(b'{')
                    || is(source, items, at, &[";"])
            })?;
            is_keyword(source, items, end, "in").then_some(start + 1..end)
        })
        .collect()
}

/// Scans left to right, so a list's closing `|` is never read as opening another.
fn closure_parameters(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    let mut regions = Vec::new();
    let mut at = 0;
    while at < items.len() {
        if is(source, items, at, &["|"]) && !follows_operand(source, items, at) {
            let Some(close) = (at + 1..items.len()).find(|&index| is(source, items, index, &["|"]))
            else {
                break;
            };
            regions.push(at + 1..close);
            at = close;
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
            is(source, items, previous, PATH_KEYWORDS) || is(source, items, previous, &["await"])
        }
        _ => is(source, items, previous, &["?"]),
    }
}

fn fn_parameters(source: &str, items: &[RustToken]) -> Vec<Range<usize>> {
    (0..items.len())
        .filter(|&at| {
            is_keyword(source, items, at, "fn")
                && items
                    .get(at + 1)
                    .is_some_and(|name| matches!(name.kind, TokenKind::Ident | TokenKind::Meta))
        })
        .map(|at| past_generics(source, items, at + 2))
        .filter(|&open| {
            items
                .get(open)
                .is_some_and(|group| group.kind == TokenKind::Group(b'('))
        })
        .map(|open| open..open + 1)
        .collect()
}

/// The index just past the `<..>` generics opening at `items[at]`, or `at` when none opens there. The brackets
/// nest and `>>` closes two; `->` is its own token and closes none. Unclosed: the end of `items`.
fn past_generics(source: &str, items: &[RustToken], at: usize) -> usize {
    if !is(source, items, at, &["<"]) {
        return at;
    }
    let mut depth = 0;
    for (index, token) in items.iter().enumerate().skip(at) {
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

/// Whether an arm starts at `items[at]` right after a `{ .. }` block that ends the previous arm's body without a
/// comma: `A => {} B(x)`, `A => if c { 1 } else { 2 } B(x)`, `A => match w { .. } B(x)`. A `=>` must come before the
/// block with no `,` or `;` between them, and `items[at]` must start a pattern (a name other than `else`, `_`
/// included; a path keyword `self`, `Self`, `super`, `crate` or `$crate`; `ref` or `mut`; a literal; a `(` or `[`
/// group; `&`, `|` or `::`; `as` is a keyword, never a name), so `{ 1 } else` and `{ x }.m()` start nothing.
fn after_block_arm(source: &str, items: &[RustToken], at: usize) -> bool {
    let Some(block) = at.checked_sub(1) else {
        return false;
    };
    let starts_pattern = match items[at].kind {
        TokenKind::Ident => !is(source, items, at, &["else"]),
        TokenKind::Keyword => {
            is(source, items, at, PATH_KEYWORDS) || is(source, items, at, &["ref", "mut"])
        }
        TokenKind::Meta => is(source, items, at, &["$crate"]),
        TokenKind::Literal | TokenKind::Group(b'(') | TokenKind::Group(b'[') => true,
        _ => is(source, items, at, &["&", "&&", "|", "::"]),
    };
    starts_pattern
        && items[block].kind == TokenKind::Group(b'{')
        && (0..block)
            .rev()
            .find(|&index| is(source, items, index, &["=>", ",", ";"]))
            .is_some_and(|index| is(source, items, index, &["=>"]))
}
