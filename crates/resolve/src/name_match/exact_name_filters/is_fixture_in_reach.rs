//! `is_fixture_in_reach`: whether a test at a path can take a node as a pytest fixture by name.

use ::shared::Node;

/// Whether a test at `file_path` can take `n` as a fixture by name (fork `isFixtureInReach`,
/// `name-matcher.ts:4701-4709`): a fixture of its own module; anything in a `conftest.py` of its directory or one
/// above; or a fixture in a module such a `conftest.py` pulls in. A test module's own fixture is that module's alone.
/// `is_fixture` is whether `n` is a pytest fixture (`is_pytest_fixture`), and `plugged` the module files the
/// `conftest.py` files above `file_path` pull in (`plugged_fixture_modules`); each is asked only when the answer needs
/// it.
pub(crate) fn is_fixture_in_reach(
    n: &Node,
    file_path: &str,
    is_fixture: impl FnOnce() -> bool,
    plugged: impl FnOnce() -> Vec<String>,
) -> bool {
    if n.file_path == file_path {
        return is_fixture();
    }
    if n.file_path == "conftest.py" {
        return true;
    }
    if let Some(dir) = n.file_path.strip_suffix("/conftest.py") {
        return file_path.strip_prefix(dir).is_some_and(|rest| rest.starts_with('/'));
    }
    if !is_fixture() {
        return false;
    }
    plugged()
        .iter()
        .any(|m| n.file_path == *m || n.file_path.strip_suffix(m.as_str()).is_some_and(|head| head.ends_with('/')))
}
