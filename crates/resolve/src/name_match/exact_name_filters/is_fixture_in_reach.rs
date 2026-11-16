//! `is_fixture_in_reach`: whether a test at a path can take a node as a pytest fixture by name.

use super::super::ExactNameMemo;
use super::is_pytest_fixture;
use super::plugged_fixture_modules;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether a test at `file_path` can take `n` as a fixture by name (fork `isFixtureInReach`,
/// `name-matcher.ts:4701-4709`): a fixture of its own module; anything in a `conftest.py` of its directory or one
/// above; or a fixture in a module such a `conftest.py` pulls in (`plugged_fixture_modules`). A test module's own
/// fixture is that module's alone. Files are read through `memo`.
pub(crate) fn is_fixture_in_reach(n: &Node, file_path: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if n.file_path == file_path {
        return is_pytest_fixture(n, ctx, memo);
    }
    if n.file_path == "conftest.py" {
        return true;
    }
    if let Some(dir) = n.file_path.strip_suffix("/conftest.py") {
        return file_path.strip_prefix(dir).is_some_and(|rest| rest.starts_with('/'));
    }
    if !is_pytest_fixture(n, ctx, memo) {
        return false;
    }
    plugged_fixture_modules(file_path, ctx)
        .iter()
        .any(|m| n.file_path == *m || n.file_path.strip_suffix(m.as_str()).is_some_and(|head| head.ends_with('/')))
}
