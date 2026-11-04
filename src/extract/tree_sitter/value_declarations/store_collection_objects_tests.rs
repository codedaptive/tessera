use super::store_collection_objects::store_collection_objects;
use crate::extract::tree_sitter::members_types::sibling_test_support::{find, with_syntax};

#[test]
fn u1_sibling_store_collection_objects() {
 let source = "const x = { actions: {}, getters: {}, mutations: {} };";
 with_syntax("javascript", source, |root| { assert_eq!(store_collection_objects(find(root, "object").unwrap(), source).len(), 3); });
}
