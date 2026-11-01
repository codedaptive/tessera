//! `Store::write_transaction`: after a failed `COMMIT` the store is out of the transaction and the next write
//! commits (PersistenceKit issue 4 in `docs/MOOT-KIT-ISSUES.md`).

use super::test_store::{file, node, writer};
use super::{Store, StoreBatch, StoreError};

/// A second, raw connection adds a table whose foreign key to `nodes(id)` is checked only at `COMMIT`, and a row
/// in it pinning node `id`. Deleting that node then fails at `COMMIT`, not at the `DELETE`: the only failed commit
/// a test can force through the Kit's own calls.
fn pin_node_until_commit(db: &std::path::Path, id: &str) {
    let raw = rusqlite::Connection::open(db).expect("a raw connection");
    raw.execute_batch(
        "CREATE TABLE pin (node TEXT REFERENCES nodes(id) DEFERRABLE INITIALLY DEFERRED)",
    )
    .expect("create the pin table");
    raw.execute("INSERT INTO pin (node) VALUES (?1)", [id])
        .expect("pin the node");
}

fn write_one(store: &Store, id: &str, path: &str) -> Result<(), StoreError> {
    let nodes = [node(id, id, path, 1)];
    let files = [file(path, "h")];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            files: &files,
            ..StoreBatch::default()
        })
        .map(|_| ())
}

#[test]
fn the_write_after_a_failed_commit_succeeds_and_the_failed_one_is_undone() {
    let (dir, store) = writer("failed-commit");
    let db = dir.join(".codegraph/tessera.db");
    write_one(&store, "n1", "a.ts").expect("first write");
    pin_node_until_commit(&db, "n1");

    let failed = store.delete_file_rows("a.ts");
    assert!(
        matches!(failed, Err(StoreError::Kit(_))),
        "the commit fails: {failed:?}"
    );
    write_one(&store, "n2", "b.ts").expect("the next write commits");

    let reader = Store::open_reader(&db).expect("a reader");
    assert!(reader.node_by_id("n1").expect("read").is_some());
    assert!(reader.node_by_id("n2").expect("read").is_some());
    assert!(reader.file_by_path("a.ts").expect("read").is_some());
}

#[test]
fn a_failed_commit_leaves_the_writer_able_to_delete_and_park() {
    let (dir, store) = writer("failed-commit-again");
    let db = dir.join(".codegraph/tessera.db");
    write_one(&store, "n1", "a.ts").expect("first write");
    write_one(&store, "n3", "c.ts").expect("second write");
    pin_node_until_commit(&db, "n1");

    assert!(store.delete_file_rows("a.ts").is_err());
    assert!(
        store.delete_file_rows("a.ts").is_err(),
        "fails again, cleanly"
    );
    assert_eq!(store.delete_file_rows("c.ts").expect("delete"), 1);
    assert_eq!(store.park_references(&[]).expect("park"), 0);
    assert_eq!(store.counts().expect("counts").nodes, 1);
}
