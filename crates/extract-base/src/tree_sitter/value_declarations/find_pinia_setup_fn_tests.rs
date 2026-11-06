use super::find_pinia_setup_fn::find_pinia_setup_fn;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;

#[test]
fn u1_sibling_find_pinia_setup_fn() {
 let source = "defineStore(\"id\", () => { return {}; });";
 with_syntax("javascript", source, |root| { let call = find(root, "call_expression").unwrap(); assert_eq!(find_pinia_setup_fn(call, source).unwrap().kind(), "arrow_function"); });
}
