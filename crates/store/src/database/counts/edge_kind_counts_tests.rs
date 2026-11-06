//! `Store::edge_kind_counts`: only kinds with edges.

use crate::shared::EdgeKind;
use crate::store::database::test_store::seeded;

#[test]
fn counts_the_kinds_present() {
    let (_dir, store) = seeded("edge-kind-counts");
    let counts = store.edge_kind_counts().expect("count");
    assert!(counts.contains(&(EdgeKind::Calls, 3)));
    assert!(counts.contains(&(EdgeKind::References, 1)));
    assert_eq!(counts.len(), 2);
}
