//! Computation is independent of the memo and returns no file for an empty graph.
use super::add_file::add_file;
use super::compute_dominant_file::compute_dominant_file;
use crate::store::database::test_store::writer;
#[test]
fn dominant_fresh_computation_agrees_with_public_answer() {
    let (_dir, store) = writer("dominant-fresh");
    assert_eq!(compute_dominant_file(&store).unwrap(), None);
    add_file(&store, "core.ts", 30, false);
    assert_eq!(
        compute_dominant_file(&store).unwrap(),
        store.dominant_file().unwrap()
    );
}
