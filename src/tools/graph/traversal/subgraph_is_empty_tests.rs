//! `Subgraph::is_empty`.

use crate::shared::NodeKind;
use crate::tools::graph::test_support::t_node;
use crate::tools::graph::traversal::Subgraph;

#[test]
fn is_empty_until_a_node_is_inserted() {
    let mut sub = Subgraph::default();
    assert!(sub.is_empty());
    sub.insert(t_node("A", NodeKind::Function));
    assert!(!sub.is_empty());
}
