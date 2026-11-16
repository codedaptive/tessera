//! Whether a Python function's decorator lines make it a pytest fixture.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::shared::{Language, Node, NodeKind};

/// Fork `^@(?:\w+\.)*fixture\b` (name-matcher.ts:4786), `\w` and `\b` ASCII as in JavaScript.
static FIXTURE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^@(?:[A-Za-z0-9_]+\.)*fixture(?-u:\b)").ok());

/// How many lines above the `def` line are read for decorators (fork `i >= n.startLine - 16`).
const REACH: usize = 15;

/// Whether the decorator lines above the Python function `n`'s `def` hold `@fixture` or `@pkg.fixture`, with or
/// without arguments (fork `isDecoratedFixture`, name-matcher.ts:4776-4789). The file is read upward from the line
/// above the `def`: each line starts with `@`, or sits inside a decorator's parentheses (a decorator whose arguments
/// span lines); the first line that is neither ends the run.
pub(crate) fn is_decorated_fixture(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    if n.language != Language::Python || n.kind != NodeKind::Function {
        return false;
    }
    let lines = file_lines(ctx, &n.file_path).unwrap_or_default();
    let def = (n.start_line as usize).saturating_sub(1);
    let mut open = 0i64;
    for i in (def.saturating_sub(REACH)..def).rev() {
        let text = lines.get(i).map_or("", |l| l.trim());
        open += text
            .chars()
            .map(|c| match c {
                ')' => 1,
                '(' => -1,
                _ => 0,
            })
            .sum::<i64>();
        if open > 0 {
            continue;
        }
        if !text.starts_with('@') {
            return false;
        }
        if FIXTURE.as_ref().is_some_and(|re| re.is_match(text)) {
            return true;
        }
    }
    false
}
