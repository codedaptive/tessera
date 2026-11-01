//! Recorded supertype edges read back through the trait.

use super::{MemoryContext, ResolutionContext};
use crate::resolve::test_support::node;
use crate::shared::{Language, NodeKind};

fn class(id: &str) -> crate::shared::Node {
    node(id, NodeKind::Class, id, id, "a.swift", Language::Swift, 1)
}

#[test]
fn supertype_nodes_come_back_in_edge_order_and_unknown_ids_are_dropped() {
    let mut ctx = MemoryContext::default();
    for id in ["A", "B", "C"] {
        ctx.add_node(class(id));
    }
    ctx.record_supertype("A", "C");
    ctx.record_supertype("A", "B");
    ctx.record_supertype("A", "gone");
    let ids: Vec<String> = ctx
        .get_supertype_nodes("A")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, ["C", "B"]);
    assert!(ctx.get_supertype_nodes("B").is_empty());
}
