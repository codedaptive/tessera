//! `plugged_fixture_modules`: the fixture modules the `conftest.py` files above a test pull in.

use std::sync::LazyLock;

use ::resolve_base::context::ResolutionContext;
use regex::Regex;

// Fork `name-matcher.ts:4724-4726`, JavaScript's ASCII `\w` written out. A compile error finds nothing.
static STAR_IMPORT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*from\s+([A-Za-z0-9_.]+)\s+import\s+\*"));
static PLUGINS: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*pytest_plugins\s*=\s*[\[(]([^\])]*)[\])]"));
static PLUGIN: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r#"["']([A-Za-z0-9_.]+)["']"#));

/// The module files (`tests/fixtures/cli.py`) that the `conftest.py` of `file_path`'s directory and of each directory
/// above it, nearest first, star-import (`from tests.fixtures.cli import *`) or list in `pytest_plugins` (fork
/// `pluggedFixtureModules`, `name-matcher.ts:4714-4731`); per `conftest.py`, its star imports, then its plugins. Not
/// kept between calls: the fork keeps it per directory (`PY_PLUGGED_MODULES`, `:4711`), and here it is asked only for
/// a fixture outside every `conftest.py` and outside the calling file.
pub(crate) fn plugged_fixture_modules(file_path: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let (Ok(star_import), Ok(plugins), Ok(plugin)) = (&*STAR_IMPORT, &*PLUGINS, &*PLUGIN) else {
        return Vec::new();
    };
    let module_file = |dotted: &str| format!("{}.py", dotted.replace('.', "/"));
    let mut modules = Vec::new();
    let mut dir = file_path.rsplit_once('/').map_or("", |(dir, _)| dir);
    loop {
        let conftest = if dir.is_empty() { "conftest.py".to_owned() } else { format!("{dir}/conftest.py") };
        if let Some(text) = ctx.read_file(&conftest) {
            modules.extend(star_import.captures_iter(&text).map(|m| module_file(&m[1])));
            if let Some(list) = plugins.captures(&text) {
                modules.extend(plugin.captures_iter(&list[1]).map(|m| module_file(&m[1])));
            }
        }
        if dir.is_empty() {
            return modules;
        }
        dir = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
    }
}
