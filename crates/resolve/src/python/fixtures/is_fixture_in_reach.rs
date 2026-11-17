//! Whether a pytest fixture is one a test file can take by name.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::{is_pytest_fixture, plugged_fixture_modules};

/// Fork `^(.*?)(?:^|\/)conftest\.py$` (name-matcher.ts:4703): a `conftest.py` and its directory.
static CONFTEST: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(.*?)(?:^|/)conftest\.py$").ok());

/// Whether a test at `file_path` can take the function `n` as a fixture by name (fork `isFixtureInReach`,
/// name-matcher.ts:4701-4709): a fixture its own module defines; anything the `conftest.py` of its directory or of a
/// directory above it defines; or a fixture in a module those `conftest.py` files pull in
/// (`plugged_fixture_modules`). Another test module's fixture is that module's alone.
pub(crate) fn is_fixture_in_reach(n: &Node, file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    if n.file_path == file_path {
        return is_pytest_fixture(n, ctx);
    }
    if let Some(conftest) = CONFTEST.as_ref().and_then(|re| re.captures(&n.file_path)) {
        let dir = &conftest[1];
        return dir.is_empty() || file_path.starts_with(&format!("{dir}/"));
    }
    is_pytest_fixture(n, ctx)
        && plugged_fixture_modules(file_path, ctx)
            .iter()
            .any(|m| n.file_path == *m || n.file_path.ends_with(&format!("/{m}")))
}
