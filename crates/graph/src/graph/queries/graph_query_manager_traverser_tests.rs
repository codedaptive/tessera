//! `GraphQueryManager::traverser` is a traverser over the same reader.

use crate::tools::graph::queries::GraphQueryManager;
use crate::tools::graph::test_support::graph_fixture;

#[test]
fn the_traverser_reads_the_same_graph() {
    let g = graph_fixture();
    let callers = GraphQueryManager::new(&g)
        .traverser()
        .get_callers("fn:formatValue", 1);
    assert_eq!(callers[0].node.id, "fn:processValue");
}
