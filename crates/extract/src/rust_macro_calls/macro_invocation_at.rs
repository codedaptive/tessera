//! `macro_invocation_at`: the token-tree parts of a macro invocation that hold calls to read.

use super::{token_is, RustToken, TokenKind};

/// When `items[bang]` is the `!` of a macro invocation (`name!(..)`, `name![..]`, `name!{..}`) or of
/// `macro_rules! name {..}`, the token slices whose calls are read, and the index just past the invocation.
/// - `macro_rules!`: the right-hand side (transcriber) of each rule, never its left-hand pattern;
/// - `matches!`: the scrutinee before the first top-level comma, and the guard after a top-level `if`; the pattern
///   between them names constructors, not calls;
/// - `routes!` and `catchers!`: nothing. The kernel reads a bare `routes!`/`catchers!` inside a function body; this
///   reader reads none of them, so no handler is counted twice;
/// - any other macro: its whole token tree.
pub(crate) fn macro_invocation_at<'t>(
    source: &str,
    items: &'t [RustToken],
    bang: usize,
) -> Option<(Vec<&'t [RustToken]>, usize)> {
    let name = items
        .get(bang.checked_sub(1)?)
        .filter(|token| token.kind == TokenKind::Ident)?;
    if !token_is(source, items.get(bang), "!") {
        return None;
    }
    let is_group = |token: &&RustToken| matches!(token.kind, TokenKind::Group(_));
    if &source[name.start..name.end] == "macro_rules" {
        let named = items
            .get(bang + 1)
            .is_some_and(|token| token.kind == TokenKind::Ident);
        let rules_at = bang + 1 + usize::from(named);
        let rules = items.get(rules_at).filter(is_group)?;
        return Some((transcribers(source, &rules.children), rules_at + 1));
    }
    let body = &items.get(bang + 1).filter(is_group)?.children;
    let parts = match &source[name.start..name.end] {
        "routes" | "catchers" => Vec::new(),
        "matches" => matches_parts(source, body),
        _ => vec![body.as_slice()],
    };
    Some((parts, bang + 2))
}

/// Each rule is `(pattern) => {transcriber}`: the groups written right after `=>`.
fn transcribers<'t>(source: &str, rules: &'t [RustToken]) -> Vec<&'t [RustToken]> {
    rules
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(index, token)| {
            matches!(token.kind, TokenKind::Group(_))
                && token_is(source, rules.get(index - 1), "=>")
        })
        .map(|(_, token)| token.children.as_slice())
        .collect()
}

fn matches_parts<'t>(source: &str, body: &'t [RustToken]) -> Vec<&'t [RustToken]> {
    let Some(comma) = body
        .iter()
        .position(|token| token_is(source, Some(token), ","))
    else {
        return vec![body];
    };
    let guard = body[comma..]
        .iter()
        .position(|token| token.kind == TokenKind::Keyword && token_is(source, Some(token), "if"));
    let mut parts = vec![&body[..comma]];
    parts.extend(guard.map(|at| &body[comma + at + 1..]));
    parts
}
