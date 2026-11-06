use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_extract_type_alias() {
    let result = run("typescript", Language::Typescript, "type Alias = Custom;");
    let node = result.nodes.iter().find(|n| n.name == "Alias").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}
