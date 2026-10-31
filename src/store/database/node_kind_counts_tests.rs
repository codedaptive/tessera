//! `Store::node_kind_counts`: only kinds with nodes.

use super::test_store::seeded;
use crate::shared::NodeKind;

#[test]
fn counts_the_kinds_present() {
    let (_dir, store) = seeded("node-kind-counts");
    assert_eq!(
        store.node_kind_counts().expect("count"),
        [(NodeKind::Function, 3)]
    );
}
