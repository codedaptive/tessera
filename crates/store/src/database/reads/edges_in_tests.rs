//! `Store::edges_in`: by target, ordered by kind then source; coordinates round-trip.

use crate::shared::EdgeKind;
use crate::store::database::test_store::seeded;

#[test]
fn lists_incoming_edges_by_kind_then_source() {
    let (_dir, store) = seeded("edges-in");
    let sources: Vec<String> = store
        .edges_in("b1", &[])
        .expect("read")
        .into_iter()
        .map(|e| e.source)
        .collect();
    assert_eq!(sources, ["a1", "a2"]);
    let into_a2 = store.edges_in("a2", &[EdgeKind::Calls]).expect("read");
    assert_eq!((into_a2.len(), into_a2[0].line), (1, None));
}
