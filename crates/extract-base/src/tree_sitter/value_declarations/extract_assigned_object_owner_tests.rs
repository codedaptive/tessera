use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_extract_assigned_object_owner() {
    let result = run("javascript", Language::Javascript, "window.api = { f() { target(); } };");
    let node = result.nodes.iter().find(|n| n.name == "api").expect("declared symbol");
    assert_eq!(node.qualified_name, "window.api");
}
