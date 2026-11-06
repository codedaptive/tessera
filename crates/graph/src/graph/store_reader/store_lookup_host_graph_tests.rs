//! `StoreLookupHost::graph`: the graph reader the host reads through.

use crate::shared::NodeKind;
use crate::tools::graph::reader::GraphReader;
use crate::tools::graph::test_support::t_node;
use crate::tools::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

#[test]
fn reads_the_same_index() {
    let index = TestIndex::new("host-graph", &[t_node("A", NodeKind::Function)], &[], &[]);
    let host = StoreLookupHost::open(&index.folder().join("tessera.db"), SearchOptions::default())
        .unwrap();
    assert_eq!(host.graph().node_count(), 1);
}
