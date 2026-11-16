use super::is_fixture_in_reach;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4701-4708: a parent conftest is in reach, a sibling conftest is not.
    #[test]
    fn zit_fixture_reach_parent_not_sibling() {
        let ctx = MemoryContext::default();
        let memo = ExactNameMemo::default();
        let mut n = node("red", NodeKind::Function, "red", "red", "tests/conftest.py", Language::Python, 1);
        assert!(is_fixture_in_reach(&n, "tests/unit/test_a.py", &ctx, &memo));
        n.file_path = "other/conftest.py".into();
        assert!(!is_fixture_in_reach(&n, "tests/unit/test_a.py", &ctx, &memo));
    }

    /// Fork name-matcher.ts:4705-4708,4724-4726: only decorated fixtures in plugged modules are in reach.
    #[test]
    fn zit_fixture_reach_star_and_plugin_modules() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/conftest.py", "from fixtures.cli import *\npytest_plugins = ['fixtures.db']\n");
        let memo = ExactNameMemo::default();
        for path in ["fixtures/cli.py", "fixtures/db.py"] {
            let mut n = node("red", NodeKind::Function, "red", "red", path, Language::Python, 1);
            n.decorators = Some(vec!["pytest.fixture".into()]);
            assert!(is_fixture_in_reach(&n, "tests/unit/test_a.py", &ctx, &memo));
            n.decorators = None;
            assert!(!is_fixture_in_reach(&n, "tests/unit/test_a.py", &ctx, &memo));
        }
    }
}
