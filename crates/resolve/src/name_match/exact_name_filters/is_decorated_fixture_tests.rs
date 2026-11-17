use super::is_decorated_fixture;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

/// Whether the function `red` on `line` of `source` is decorated as a fixture.
fn decorated(source: &str, line: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("fixtures.py", source);
    let n = node("red", NodeKind::Function, "red", "red", "fixtures.py", Language::Python, line);
    is_decorated_fixture(&n, &ctx, &ExactNameMemo::default())
}

/// Fork name-matcher.ts:4781-4786: the decorator lines are read upward; other decorators are passed, the first line
/// that is no decorator ends the search, and only `@fixture` / `@a.b.fixture` as a whole word counts.
#[test]
fn zut_python_decorated_fixture_walks_decorator_lines() {
    for (source, line, expected) in [
        ("@fixture\ndef red():\n", 2, true),
        ("@pytest.fixture\n@other\ndef red():\n", 3, true),
        ("@pytest.fixture\nx = 1\ndef red():\n", 3, false),
        ("@pytest.fixtures\ndef red():\n", 2, false),
        ("@pytest.fixture\ndef red():\n", 1, false),
    ] {
        assert_eq!(decorated(source, line), expected, "{source:?} at {line}");
    }
}

/// Fork name-matcher.ts:4783-4784: lines inside a decorator's open parentheses are passed.
#[test]
fn zut_python_decorated_fixture_passes_decorator_arguments() {
    assert!(decorated("@pytest.fixture(\n    params=[1,\n            2],\n)\ndef red():\n", 5));
}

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
