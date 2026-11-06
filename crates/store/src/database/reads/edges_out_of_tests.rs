//! `Store::edges_out_of`: outgoing edges of many nodes.

use crate::shared::EdgeKind;
use crate::store::database::test_store::seeded;

#[test]
fn collects_the_outgoing_edges_of_every_source() {
    let (_dir, store) = seeded("edges-out-of");
    assert_eq!(
        store.edges_out_of(&["a1", "a2"], &[]).expect("read").len(),
        3
    );
    assert_eq!(
        store
            .edges_out_of(&["a1", "a2"], &[EdgeKind::Calls])
            .expect("read")
            .len(),
        2
    );
}
