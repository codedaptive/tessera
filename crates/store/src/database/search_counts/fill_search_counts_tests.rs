use crate::database::test_store::{node, writer};
use crate::{Store, StoreBatch, StoreError};

#[test]
fn fill_search_counts_rebuilds_all_nodes_and_clears_pending() {
    let (_dir, store) = writer("fill-search-counts");
    let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let db = rusqlite::Connection::open(store.path()).unwrap();
    db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths; INSERT INTO search_lengths (node_id, file_path, length) VALUES ('ghost', 'g.ts', 7);").unwrap();
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    store.fill_search_counts().unwrap();
    let mut query = db.prepare("SELECT node_id, length FROM search_lengths ORDER BY node_id").unwrap();
    let lengths = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(lengths, [("a".into(), 5), ("b".into(), 5)]);
    let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
    assert_eq!(terms, 8);
    assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
}

#[test]
fn fill_search_counts_reader_refuses_without_changing_rows_or_flag() {
    let (_dir, writer) = writer("fill-search-reader");
    let nodes = [node("a", "alpha", "x.ts", 1)];
    writer.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let db = rusqlite::Connection::open(writer.path()).unwrap();
    db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths;").unwrap();
    writer.set_metadata("search_counts_pending", "1", 0).unwrap();
    let reader = Store::open_reader(writer.path()).unwrap();
    assert!(matches!(reader.fill_search_counts(), Err(StoreError::ReadOnly)));
    assert_eq!(reader.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
    let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
    let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
    assert_eq!((lengths, terms), (0, 0));
}

#[test]
fn fill_search_counts_failure_rolls_back_counts_and_flag() {
    let (_dir, store) = writer("fill-search-rollback");
    let nodes = [node("a", "alpha", "x.ts", 1)];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let db = rusqlite::Connection::open(store.path()).unwrap();
    db.execute_batch("DELETE FROM search_terms; DELETE FROM search_lengths; CREATE TRIGGER refuse_count BEFORE INSERT ON search_terms BEGIN SELECT RAISE(ABORT, 'refused'); END;").unwrap();
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    assert!(store.fill_search_counts().is_err());
    assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
    let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
    let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
    assert_eq!((lengths, terms), (0, 0));
}

#[test]
fn fill_search_counts_failure_at_the_clear_rolls_back_counts_and_keeps_flag() {
    let (_dir, store) = writer("fill-search-clear-refused");
    let nodes = [node("a", "alpha", "x.ts", 1)];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    let db = rusqlite::Connection::open(store.path()).unwrap();
    db.execute_batch("CREATE TRIGGER refuse_clear BEFORE DELETE ON project_metadata WHEN OLD.key = 'search_counts_pending' BEGIN SELECT RAISE(ABORT, 'refused'); END;").unwrap();
    assert!(store.fill_search_counts().is_err());
    assert_eq!(store.metadata("search_counts_pending").unwrap().as_deref(), Some("1"));
    let lengths: i64 = db.query_row("SELECT count(*) FROM search_lengths", [], |r| r.get(0)).unwrap();
    let terms: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
    assert_eq!((lengths, terms), (0, 0));
}

#[test]
fn fill_search_counts_replaces_stale_lengths() {
    let (_dir, store) = writer("fill-stale-counts");
    store.fill_search_counts().unwrap();
    let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
    store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let raw = rusqlite::Connection::open(store.path()).unwrap();
    raw.execute_batch("DELETE FROM search_terms; UPDATE search_lengths SET length = 99 WHERE node_id = 'a'; INSERT INTO search_lengths (node_id, file_path, length) VALUES ('ghost', 'g.ts', 7);").unwrap();
    store.set_metadata("search_counts_pending", "1", 0).unwrap();
    store.fill_search_counts().unwrap();
    let mut lengths = raw.prepare("SELECT node_id, length FROM search_lengths ORDER BY node_id").unwrap();
    let rows = lengths.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
    // a: a, alpha, x, ts, alpha; b: b, beta, y, ts, beta. The ghost row is gone.
    assert_eq!(rows, [("a".into(), 5), ("b".into(), 5)]);
    let terms: i64 = raw.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
    assert_eq!(terms, 8);
    assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
}
