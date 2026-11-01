//! `Store::nodes_by_ids`: the stored ones among many ids, each once.

use crate::store::database::test_store::seeded;

#[test]
fn returns_each_stored_id_once() {
    let (_dir, store) = seeded("nodes-by-ids");
    let mut ids: Vec<String> = store
        .nodes_by_ids(&["a1", "b1", "a1", "missing"])
        .expect("read")
        .into_iter()
        .map(|n| n.id)
        .collect();
    ids.sort();
    assert_eq!(ids, ["a1", "b1"]);
    assert!(store.nodes_by_ids(&[]).expect("read").is_empty());
}
