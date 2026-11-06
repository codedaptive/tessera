//! `Store::counts`: rows per table, pending references only.

use crate::store::database::test_store::seeded;
use crate::store::database::GraphCounts;

#[test]
fn counts_each_table() {
    let (_dir, store) = seeded("counts");
    let expected = GraphCounts {
        nodes: 3,
        edges: 4,
        files: 2,
        pending_references: 1,
    };
    assert_eq!(store.counts().expect("counts"), expected);
}
