use crate::shared::NodeKind;
use crate::tools::graph::test_support::t_node;

use super::store_graph::StoreGraph;
use super::test_index::TestIndex;

#[test]
fn closes_and_the_index_opens_again() {
    let index = TestIndex::new("close", &[t_node("A", NodeKind::Function)], &[], &[]);
    let path = index.folder().join("tessera.db");
    let second = StoreGraph::open(&path).unwrap();
    second.close().unwrap();
    assert!(StoreGraph::open(&path).unwrap().close().is_ok());
}
