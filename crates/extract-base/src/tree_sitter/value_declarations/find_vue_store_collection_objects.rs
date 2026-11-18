//! Vue store factory/new calls contribute every collection object from every object argument.

use super::{
    store_callee_name::store_callee_name, store_collection_objects::store_collection_objects,
};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

pub(crate) fn find_vue_store_collection_objects<'t>(call: Node<'t>, source: &WalkSource<'_>) -> Vec<Node<'t>> {
    let Some(callee) = call
        .child_by_field_name("function")
        .or_else(|| call.child_by_field_name("constructor"))
    else {
        return Vec::new();
    };
    if !matches!(
        store_callee_name(callee, *source),
        "defineStore" | "createStore" | "Store"
    ) {
        return Vec::new();
    }
    let Some(args) = call.child_by_field_name("arguments") else {
        return Vec::new();
    };
    args.named_children(&mut args.walk())
        .filter(|n| matches!(n.kind(), "object" | "object_expression"))
        .flat_map(|n| store_collection_objects(n, source))
        .collect()
}
