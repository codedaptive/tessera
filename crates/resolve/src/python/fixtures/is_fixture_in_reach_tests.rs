use super::is_fixture_in_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:4701-4708: ancestor conftest is visible but a sibling conftest is not.
#[test]
fn zut_fixture_reach_ancestor_and_sibling() {
    let ctx = MemoryContext::default();
    let mut parent = node("parent", NodeKind::Function, "runner", "runner", "tests/conftest.py", Language::Python, 1);
    parent.end_line = 1;
    let mut sibling = node("sibling", NodeKind::Function, "runner", "runner", "other/conftest.py", Language::Python, 1);
    sibling.end_line = 1;
    assert!(is_fixture_in_reach(&parent, "tests/unit/test_x.py", &ctx));
    assert!(!is_fixture_in_reach(&sibling, "tests/unit/test_x.py", &ctx));
}

// Fork name-matcher.ts:4702: a function in the test's own module is in reach only when it is a fixture.
#[test]
fn zut_fixture_reach_own_module_needs_fixture() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/test_x.py", "@pytest.fixture\ndef runner(): pass\ndef helper(): pass\n");
    let fixture = node("f", NodeKind::Function, "runner", "runner", "tests/test_x.py", Language::Python, 2);
    let plain = node("p", NodeKind::Function, "helper", "helper", "tests/test_x.py", Language::Python, 3);
    assert!(is_fixture_in_reach(&fixture, "tests/test_x.py", &ctx));
    assert!(!is_fixture_in_reach(&plain, "tests/test_x.py", &ctx));
}

// Fork name-matcher.ts:4705-4708: a fixture in a module an ancestor conftest star-imports is in reach; the same
// fixture in a module nothing plugs in, or a plain function in the plugged module, is not.
#[test]
fn zut_fixture_reach_plugged_module() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
    let mut plugged = node("a", NodeKind::Function, "runner", "runner", "tests/fixtures/cli.py", Language::Python, 1);
    plugged.decorators = Some(vec!["pytest.fixture".into()]);
    let mut unplugged = plugged.clone();
    unplugged.file_path = "tests/fixtures/other.py".into();
    let plain = node("c", NodeKind::Function, "runner", "runner", "tests/fixtures/cli.py", Language::Python, 1);
    assert!(is_fixture_in_reach(&plugged, "tests/unit/test_x.py", &ctx));
    assert!(!is_fixture_in_reach(&unplugged, "tests/unit/test_x.py", &ctx));
    assert!(!is_fixture_in_reach(&plain, "tests/unit/test_x.py", &ctx));
}
