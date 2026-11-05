//! The synthesis view borrows the supplied Store (fork 4fdda779, callback-synthesizer.ts).

use super::StoreSynthesisGraph;
use crate::resolve::test_support::TempStore;

#[test]
fn the_graph_holds_a_borrow_of_its_store() {
    let temp = TempStore::new("synthesis-store-borrow");
    let graph = StoreSynthesisGraph::new(&temp.store);
    assert!(std::ptr::eq(graph.store, &temp.store));
}
