use super::plugged_fixture_modules;
use ::resolve_base::context::MemoryContext;

// Fork name-matcher.ts:4714-4731: star imports and pytest_plugins supply fixture module paths.
#[test]
fn zut_plugged_fixture_modules_imports_and_plugins() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\npytest_plugins = [\"a.b\"]\n");
    assert_eq!(plugged_fixture_modules("tests/sub/test_x.py", &ctx), vec!["tests/fixtures/cli.py", "a/b.py"]);
}
