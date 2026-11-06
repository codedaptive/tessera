//! `Store::edges_into`: incoming edges of many nodes.

use crate::store::database::test_store::seeded;

#[test]
fn collects_the_incoming_edges_of_every_target() {
    let (_dir, store) = seeded("edges-into");
    assert_eq!(store.edges_into(&["b1", "a1"], &[]).expect("read").len(), 3);
    assert!(store.edges_into(&[], &[]).expect("read").is_empty());
}
