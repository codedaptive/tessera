use super::is_pytest_fixture;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
use super::*;

/// Fork name-matcher.ts:4690-4692: conftest nodes and fixture decorator metadata identify fixtures.
#[test]
fn zit_pytest_fixture_conftest_and_metadata() {
    let ctx = MemoryContext::default();
    let memo = ExactNameMemo::default();
    let mut n = node("red", NodeKind::Function, "red", "red", "conftest.py", Language::Python, 1);
    assert!(is_pytest_fixture(&n, &ctx, &memo));
    n.file_path = "other.py".into();
    assert!(!is_pytest_fixture(&n, &ctx, &memo));
    n.decorators = Some(vec!["pytest.fixture".into()]);
    assert!(is_pytest_fixture(&n, &ctx, &memo));
    n.decorators = Some(vec!["pytest.fixtures".into()]);
    assert!(!is_pytest_fixture(&n, &ctx, &memo));
}

/// Fork name-matcher.ts:4690-4692,4776-4789: source decorator lines identify a fixture without node metadata.
#[test]
fn zit_pytest_fixture_detects_source_decorator() {
    for (source, expected) in [
        ("import pytest\n\n@pytest.fixture\ndef red():\n    return 1\n", true),
        ("import pytest\n\n\ndef red():\n    return 1\n", false),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("fixtures.py", source);
        let n = node("red", NodeKind::Function, "red", "red", "fixtures.py", Language::Python, 4);
        assert_eq!(is_pytest_fixture(&n, &ctx, &ExactNameMemo::default()), expected);
    }
}
}
