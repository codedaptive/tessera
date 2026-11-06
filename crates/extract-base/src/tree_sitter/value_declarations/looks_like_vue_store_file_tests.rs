use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_looks_like_vue_store_file() {
    let result = run("javascript", Language::Javascript, "const actions = create(() => ({ f() { target(); } })); const namespaced = true;");
    let node = result.nodes.iter().find(|n| n.name == "f").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "target"));
}
