//! Search term insertion order and document counts across batches in a real store.

use std::collections::BTreeMap;

use rusqlite::{Connection, OpenFlags};
use shared::Node;
use store::{Store, StoreBatch};

use crate::rows::node;
use crate::temp_dir::TempDir;

fn search_node(id: &str, name: &str, path: &str) -> Node {
    let mut row = node(id, name, path, 1);
    row.qualified_name = name.into();
    row.docstring = Some("common".into());
    row.signature = None;
    row
}

fn initial_nodes() -> Vec<Node> {
    vec![
        search_node("z1", "zebra", "a.rs"),
        search_node("a2", "apple", "b.rs"),
        search_node("m3", "mango", "a.rs"),
    ]
}

fn read_only(dir: &TempDir) -> Connection {
    Connection::open_with_flags(dir.index(), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

fn terms_after(db: &Connection, rowid: i64) -> Vec<(String, String, String)> {
    db.prepare("SELECT term, file_path, node_id FROM search_terms WHERE rowid > ?1 ORDER BY rowid")
        .unwrap()
        .query_map([rowid], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn literals(rows: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
    rows.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect()
}

#[test]
fn search_terms_first_batch_is_globally_ordered() {
    let dir = TempDir::new("search-terms-first-order");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.write_batch(&StoreBatch { nodes: &initial_nodes(), ..Default::default() }).unwrap();
    let db = read_only(&dir);
    assert_eq!(terms_after(&db, 0), literals(&[
        ("a2", "b.rs", "a2"),
        ("apple", "b.rs", "a2"),
        ("common", "a.rs", "m3"),
        ("common", "a.rs", "z1"),
        ("common", "b.rs", "a2"),
        ("m3", "a.rs", "m3"),
        ("mango", "a.rs", "m3"),
        ("z1", "a.rs", "z1"),
        ("zebra", "a.rs", "z1"),
    ]));
}

#[test]
fn search_terms_rewrite_batch_is_ordered_and_counts_stay_correct() {
    let dir = TempDir::new("search-terms-rewrite-order");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.write_batch(&StoreBatch { nodes: &initial_nodes(), ..Default::default() }).unwrap();
    let db = read_only(&dir);
    let next = [search_node("z1", "berry", "b.rs"), search_node("b4", "apple", "a.rs")];
    store.write_batch(&StoreBatch { nodes: &next, ..Default::default() }).unwrap();

    let terms = ["apple", "berry", "common", "zebra"];
    let prefixes = ["", "a", "b", "ma", "z"];
    let map = |pairs: &[(&str, u64)]| -> BTreeMap<String, u64> {
        pairs.iter().map(|(key, value)| (key.to_string(), *value)).collect()
    };
    assert_eq!(store.term_document_counts(&terms, &[]).unwrap(), map(&[("apple", 2), ("berry", 1), ("common", 4), ("zebra", 0)]));
    assert_eq!(store.term_document_counts(&terms, &["b.rs"]).unwrap(), map(&[("apple", 1), ("berry", 0), ("common", 2), ("zebra", 0)]));
    assert_eq!(store.prefix_document_counts(&prefixes, &[]).unwrap(), map(&[("", 4), ("a", 2), ("b", 2), ("ma", 1), ("z", 1)]));
    assert_eq!(store.prefix_document_counts(&prefixes, &["b.rs"]).unwrap(), map(&[("", 2), ("a", 1), ("b", 1), ("ma", 1), ("z", 0)]));

    // The whole table in rowid order: batch 1's rows that survive the rewrite of `z1`, then batch 2's. SQLite
    // reuses the rowids of `z1`'s deleted rows, so batch 2 cannot be picked out by a rowid bound.
    assert_eq!(terms_after(&db, 0), literals(&[
        ("a2", "b.rs", "a2"),
        ("apple", "b.rs", "a2"),
        ("common", "a.rs", "m3"),
        ("common", "b.rs", "a2"),
        ("m3", "a.rs", "m3"),
        ("mango", "a.rs", "m3"),
        ("apple", "a.rs", "b4"),
        ("b4", "a.rs", "b4"),
        ("berry", "b.rs", "z1"),
        ("common", "a.rs", "b4"),
        ("common", "b.rs", "z1"),
        ("z1", "b.rs", "z1"),
    ]));
}
