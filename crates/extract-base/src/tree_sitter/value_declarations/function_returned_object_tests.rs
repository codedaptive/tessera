use super::function_returned_object::function_returned_object;
use crate::extract::tree_sitter::members_types::sibling_test_support::{find, with_syntax};

#[test]
fn u1_sibling_function_returned_object() {
 let source = "const f = () => ({ x: 1 });";
 with_syntax("javascript", source, |root| { let function = find(root, "arrow_function").unwrap(); assert_eq!(function_returned_object(function).unwrap().kind(), "object"); });
}
