//! `Subgraph::contains`.

use crate::shared::NodeKind;
use crate::tools::graph::test_support::t_node;
use crate::tools::graph::traversal::Subgraph;

#[test]
fn contains_answers_by_id() {
    let mut sub = Subgraph::default();
    sub.insert(t_node("A", NodeKind::Function));
    assert!(sub.contains("A") && !sub.contains("B"));
}
