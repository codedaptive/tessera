use super::is_decorated_fixture;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4776-4787: multiline decorators above a Python function identify fixtures.
    #[test]
    fn zit_python_decorated_fixture_multiline_and_kind() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("fixtures.py", "@pytest.fixture(\n    scope='module'\n)\ndef red():\n    pass\n");
        let mut n = node("red", NodeKind::Function, "red", "red", "fixtures.py", Language::Python, 4);
        let memo = ExactNameMemo::default();
        assert!(is_decorated_fixture(&n, &ctx, &memo));
        n.kind = NodeKind::Method;
        assert!(!is_decorated_fixture(&n, &ctx, &memo));
        n.kind = NodeKind::Function;
        n.language = Language::Ruby;
        assert!(!is_decorated_fixture(&n, &ctx, &memo));
    }
}
