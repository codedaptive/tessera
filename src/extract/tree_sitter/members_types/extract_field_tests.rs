use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_extract_field() {
    let result = run("csharp", Language::Csharp, "class C { Custom x = new(); }");
    let node = result.nodes.iter().find(|n| n.name == "x").expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("Custom x"));
}
