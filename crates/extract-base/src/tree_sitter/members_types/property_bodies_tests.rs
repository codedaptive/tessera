use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_property_bodies() {
    let result = run("csharp", Language::Csharp, "class C { Custom X { get { return Build(); } } }");
    let node = result.nodes.iter().find(|n| n.name == "X").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Build"));
}
