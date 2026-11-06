use super::parent_path::parent_path;
use crate::resolve::test_support::node;
use crate::shared::{Language, Node, NodeKind};

fn named(qualified: &str) -> Node {
    node(
        "n",
        NodeKind::Struct,
        "S",
        qualified,
        "A.swift",
        Language::Swift,
        1,
    )
}

#[test]
fn a_nested_type_has_its_scope_and_a_file_named_one_has_none() {
    assert_eq!(parent_path(&named("A::B::State")), Some("A::B"));
    assert_eq!(parent_path(&named("State")), None);
    assert_eq!(parent_path(&named("Sources/App/Home.swift::Home")), None);
    assert_eq!(parent_path(&named("Home.swift::Home")), None);
}
