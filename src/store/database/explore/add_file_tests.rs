//! The graph fixture stores the requested edge count and indexed generated flag.

use super::add_file::add_file;
use crate::store::database::test_store::writer;

#[test]
fn dominant_fixture_has_the_requested_shape() {
    let (_dir, store) = writer("dominant-fixture");
    add_file(&store, "plain.ts", 3, true);
    assert_eq!(store.counts().unwrap().edges, 3);
    assert!(store
        .generated_paths_among(&["plain.ts"])
        .unwrap()
        .contains("plain.ts"));
}
