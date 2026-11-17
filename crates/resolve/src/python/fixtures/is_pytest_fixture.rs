//! Whether a Python function is a pytest fixture.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::is_decorated_fixture;

/// Fork `(?:^|\.)fixture\b` (name-matcher.ts:4691), `\b` ASCII as in JavaScript.
static FIXTURE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?:^|\.)fixture(?-u:\b)").ok());

/// Whether `n` is a pytest fixture (fork `isPytestFixture`, name-matcher.ts:4690-4693): anything a `conftest.py`
/// defines, a node whose kept decorators name `fixture` or `pkg.fixture`, or a function whose decorator lines do
/// (`is_decorated_fixture`).
pub(crate) fn is_pytest_fixture(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    if n.file_path == "conftest.py" || n.file_path.ends_with("/conftest.py") {
        return true;
    }
    n.decorators
        .iter()
        .flatten()
        .any(|d| FIXTURE.as_ref().is_some_and(|re| re.is_match(d)))
        || is_decorated_fixture(n, ctx)
}
