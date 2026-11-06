use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_extract_assignment_variable() {
    let result = run("python", Language::Python, "x = build()");
    let node = result.nodes.iter().find(|n| n.name == "x").expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("= build()"));
}
