use super::is_pytest_fixture;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:4690-4693: conftest functions and nodes with fixture decorators qualify.
#[test]
fn zut_pytest_fixture_conftest_and_node_decorators() {
    let ctx = MemoryContext::default();
    let mut conftest = node("a", NodeKind::Function, "a", "a", "tests/conftest.py", Language::Python, 1);
    conftest.end_line = 1;
    let mut decorated = node("b", NodeKind::Function, "b", "b", "tests/helpers.py", Language::Python, 1);
    decorated.end_line = 1;
    decorated.decorators = Some(vec!["pytest.fixture".into()]);
    let mut plain = node("c", NodeKind::Function, "c", "c", "tests/helpers.py", Language::Python, 1);
    plain.end_line = 1;
    assert!(is_pytest_fixture(&conftest, &ctx));
    assert!(is_pytest_fixture(&decorated, &ctx));
    assert!(!is_pytest_fixture(&plain, &ctx));
}
