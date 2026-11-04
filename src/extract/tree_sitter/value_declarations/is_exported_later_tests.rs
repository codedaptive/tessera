use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_is_exported_later() {
    let result = run("javascript", Language::Javascript, "const api = create(() => ({ f() { target(); } }));\nexport default api;");
    let node = result.nodes.iter().find(|n| n.name == "f").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "target"));
}
