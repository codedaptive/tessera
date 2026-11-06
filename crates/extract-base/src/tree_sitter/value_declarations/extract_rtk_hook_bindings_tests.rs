use crate::extract::tree_sitter::members_types::sibling_test_support::run;
use crate::shared::Language;

#[test]
fn u1_sibling_extract_rtk_hook_bindings() {
    let result = run("javascript", Language::Javascript, "export const { useFetchQuery } = api;");
    let node = result.nodes.iter().find(|n| n.name == "useFetchQuery").expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("= RTK Query generated hook"));
}
