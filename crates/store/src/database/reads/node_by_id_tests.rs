//! `Store::node_by_id`: found and round-tripped, or `None`.

use crate::store::database::test_store::{node, seeded};

#[test]
fn reads_back_the_node_as_written() {
    let (_dir, store) = seeded("node-by-id");
    assert_eq!(
        store.node_by_id("a1").expect("read"),
        Some(node("a1", "alpha", "a.ts", 1))
    );
    assert_eq!(store.node_by_id("zz").expect("read"), None);
}
