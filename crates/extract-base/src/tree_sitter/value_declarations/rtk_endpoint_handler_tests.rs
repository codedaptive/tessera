use super::rtk_endpoint_handler::rtk_endpoint_handler;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;

#[test]
fn u1_sibling_rtk_endpoint_handler() {
 let source = "b.query({ query: () => target() });";
 with_syntax("javascript", source, |root| { let call = find(root, "call_expression").unwrap(); assert_eq!(rtk_endpoint_handler(call, source).unwrap().kind(), "arrow_function"); });
}
