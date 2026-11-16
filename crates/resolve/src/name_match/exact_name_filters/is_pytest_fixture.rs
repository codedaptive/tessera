//! `is_pytest_fixture`: whether a node is a pytest fixture.

use super::super::ExactNameMemo;
use super::is_decorated_fixture;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether `n` is a pytest fixture (fork `isPytestFixture`, `name-matcher.ts:4690-4693`): anything a `conftest.py`
/// defines, a node whose kept decorators name `fixture` (`@fixture`, `@pytest.fixture`; the fork's
/// `(?:^|\.)fixture\b`), or a function written under such a decorator (`is_decorated_fixture`, read through `memo`).
pub(crate) fn is_pytest_fixture(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    n.file_path == "conftest.py"
        || n.file_path.ends_with("/conftest.py")
        || n.decorators.iter().flatten().any(|d| names_fixture(d))
        || is_decorated_fixture(n, ctx, memo)
}

/// The fork's `(?:^|\.)fixture\b` anywhere in `decorator`.
fn names_fixture(decorator: &str) -> bool {
    decorator.match_indices("fixture").any(|(at, word)| {
        (at == 0 || decorator[..at].ends_with('.'))
            && !decorator[at + word.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
    })
}
