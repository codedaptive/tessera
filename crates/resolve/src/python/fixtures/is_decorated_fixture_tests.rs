use super::is_decorated_fixture;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:4776-4788: fixture decorators can carry arguments across lines.
#[test]
fn zut_decorated_fixture_multiline_arguments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@pytest.fixture(\n    scope='module',\n)\ndef runner(): pass\n");
    let mut n = node("runner", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 4);
    n.end_line = 4;
    assert!(is_decorated_fixture(&n, &ctx));
}

// Fork name-matcher.ts:4776-4788: a single-line decorator with keyword arguments also qualifies.
#[test]
fn zut_decorated_fixture_single_line_arguments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@pytest.fixture(scope=\"module\")\ndef runner(): pass\n");
    let mut n = node("runner", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 2);
    n.end_line = 2;
    assert!(is_decorated_fixture(&n, &ctx));
}

// Fork name-matcher.ts:4776-4788: unrelated decorators are not fixtures.
#[test]
fn zut_decorated_fixture_rejects_unrelated_decorator() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@pytest.mark.slow\ndef runner(): pass\n");
    let mut n = node("runner", NodeKind::Function, "runner", "runner", "a.py", Language::Python, 2);
    n.end_line = 2;
    assert!(!is_decorated_fixture(&n, &ctx));
}
