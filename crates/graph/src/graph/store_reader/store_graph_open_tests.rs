//! `StoreGraph::open`: a reader over an existing index; no index is the store's error, and no file is created.

use crate::shared::NodeKind;
use crate::store::StoreError;
use crate::tools::graph::reader::GraphReader;
use crate::tools::graph::test_support::t_node;

use super::store_graph::StoreGraph;
use super::test_index::TestIndex;

#[test]
fn opens_an_index_the_writer_made() {
    let index = TestIndex::new("open", &[t_node("A", NodeKind::Function)], &[], &[]);
    assert_eq!(index.graph.node_count(), 1);
    assert!(index.graph.take_error().is_none());
}

#[test]
fn a_missing_index_is_no_index_and_stays_missing() {
    let index = TestIndex::new("open-missing", &[], &[], &[]);
    let path = index.folder().join("absent.db");
    let opened = StoreGraph::open(&path);
    assert!(matches!(opened, Err(StoreError::NoIndex { .. })));
    assert!(!path.exists());
}
