//! `is_decorated_fixture`: whether a Python function is written under a `@...fixture` decorator.

use super::super::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether `n`, a Python function, has a `@fixture` or `@a.b.fixture` decorator (fork `isDecoratedFixture`,
/// `name-matcher.ts:4776-4789`). Python decorators are not kept on the node, so the up to 15 lines above its `def`
/// are read upward: each is a decorator line (starting with `@`) or sits inside one's parentheses; the first line
/// that is neither ends the search. The file is read through `memo`; one that cannot be read has no decorators.
pub(crate) fn is_decorated_fixture(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if n.language != Language::Python || n.kind != NodeKind::Function {
        return false;
    }
    let file = memo.file(ctx, &n.file_path);
    let lines = file.as_deref().map_or(&[][..], |f| f.lines.as_slice());
    let def = i64::from(n.start_line);
    // The fork's `open`, closing minus opening parentheses so far, is positive while `closes > opens`.
    let (mut closes, mut opens) = (0, 0);
    for at in (0.max(def - 16)..=def - 2).rev() {
        let text = usize::try_from(at).ok().and_then(|at| lines.get(at)).map_or("", |l| l.trim());
        closes += text.matches(')').count();
        opens += text.matches('(').count();
        if closes > opens {
            continue;
        }
        let Some(decorator) = text.strip_prefix('@') else {
            return false;
        };
        if names_fixture(decorator) {
            return true;
        }
    }
    false
}

/// The fork's `(?:\w+\.)*fixture\b` at the start of a decorator's text after its `@`.
fn names_fixture(mut decorator: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    loop {
        if decorator.strip_prefix("fixture").is_some_and(|rest| !rest.starts_with(is_word)) {
            return true;
        }
        let word = decorator.find(|c: char| !is_word(c)).unwrap_or(decorator.len());
        match decorator[word..].strip_prefix('.') {
            Some(rest) if word > 0 => decorator = rest,
            _ => return false,
        }
    }
}
