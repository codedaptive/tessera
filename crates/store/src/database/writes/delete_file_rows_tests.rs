//! `Store::delete_file_rows`: the file, its nodes, their edges both ways and their references go; others stay.

use crate::store::database::test_store::seeded;

#[test]
fn removes_a_file_and_everything_hanging_off_its_nodes() {
    let (_dir, store) = seeded("delete-file");
    assert_eq!(store.delete_file_rows("b.ts").expect("delete"), 1);
    let counts = store.counts().expect("counts");
    // a1 -> b1, a2 -> b1 and b1 -> a2 touched b1; only a2 -> a1 stays.
    assert_eq!((counts.nodes, counts.edges, counts.files), (2, 1, 1));
    assert!(store.file_by_path("b.ts").expect("read").is_none());
    assert!(store.node_by_id("b1").expect("read").is_none());
}

#[test]
fn removes_the_references_from_its_nodes() {
    let (_dir, store) = seeded("delete-refs");
    store.delete_file_rows("a.ts").expect("delete");
    assert_eq!(store.counts().expect("counts").pending_references, 0);
}

#[test]
fn a_path_with_nothing_stored_deletes_nothing() {
    let (_dir, store) = seeded("delete-none");
    assert_eq!(store.delete_file_rows("missing.ts").expect("delete"), 0);
    assert_eq!(store.counts().expect("counts").nodes, 3);
}

#[test]
fn another_files_references_stay() {
    let (_dir, store) = seeded("delete-keeps-refs");
    // The one pending reference is from a1, in a.ts.
    store.delete_file_rows("b.ts").expect("delete");
    assert_eq!(store.counts().expect("counts").pending_references, 1);
}
