//! Measures a 200,000-node, 600,000-edge write and the SQLite space used by search-count B-trees.
//!
//! Times the write with `measure_support`'s `Spent`: wall time, CPU time and instructions retired.
//!
//! Run once: `make zone-test-one DIR=crates/store/tests/store GROUP=integration CARGO_TEST_ARGS="--release -- --ignored --nocapture --test-threads=1 measure_the_search_terms_write"`.

use rusqlite::{Connection, OpenFlags};
use shared::{Edge, EdgeKind, FileRecord, Node};
use store::{Store, StoreBatch};

use crate::measure_support::{file_path, id, Sequence, Spent};
use crate::rows::{file, node};
use crate::temp_dir::TempDir;

const FILES: usize = 4_000;
const NODES_PER_FILE: usize = 50;
const EDGES_PER_FILE: usize = 150;
const NAMES: usize = 20_000;

fn file_rows(f: usize, seq: &mut Sequence) -> (Vec<Node>, Vec<Edge>, FileRecord) {
    let total = FILES * NODES_PER_FILE;
    let path = file_path(f);
    let first = f * NODES_PER_FILE;
    let nodes = (first..first + NODES_PER_FILE)
        .map(|i| node(&id(i), &format!("name_{}", i % NAMES), &path, (i - first) as u32 * 10 + 1))
        .collect();
    let edges = (0..EDGES_PER_FILE).map(|e| Edge {
        source: id(first + e % NODES_PER_FILE),
        target: id(seq.below(total)),
        kind: if e % 5 == 0 { EdgeKind::References } else { EdgeKind::Calls },
        metadata: None,
        line: Some(e as u32 + 1),
        column: Some(4),
        provenance: None,
    }).collect();
    (nodes, edges, file(&path, &format!("hash-{f}")))
}

fn print_btrees(db: &Connection, table: &str) -> rusqlite::Result<()> {
    let mut statement = db.prepare("SELECT name, count(*), sum(pgsize) FROM dbstat WHERE name IN (SELECT name FROM sqlite_master WHERE tbl_name=?1) GROUP BY name")?;
    let rows = statement.query_map([table], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)))?;
    for row in rows {
        let (name, pages, bytes) = row?;
        println!("{name}: {pages} pages, {bytes} bytes");
    }
    Ok(())
}

#[test]
#[ignore]
fn measure_the_search_terms_write() {
    let dir = TempDir::new("measure-search-terms");
    let store = Store::open_writer(&dir.index()).expect("open");
    let mut seq = Sequence(0x5EED);
    let (_, spent) = Spent::of(|| {
        for start in (0..FILES).step_by(200) {
            let (mut nodes, mut edges, mut files) = (Vec::new(), Vec::new(), Vec::new());
            for f in start..start + 200 {
                let (n, e, r) = file_rows(f, &mut seq);
                nodes.extend(n);
                edges.extend(e);
                files.push(r);
            }
            store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, references: &[], files: &files }).expect("write");
        }
    });
    println!("search_terms write (200 files per batch): {}", spent.total());
    assert_eq!(store.counts().expect("counts").nodes, 200_000);
    store.close().expect("close");

    let db = Connection::open_with_flags(dir.index(), OpenFlags::SQLITE_OPEN_READ_ONLY).expect("read-only database");
    let count: i64 = db.query_row("SELECT count(*) FROM search_terms", [], |row| row.get(0)).expect("search_terms count");
    let pages: i64 = db.query_row("PRAGMA page_count", [], |row| row.get(0)).expect("page count");
    let size: i64 = db.query_row("PRAGMA page_size", [], |row| row.get(0)).expect("page size");
    println!("search_terms: {count} rows; database: {pages} pages, {size} bytes per page");
    for table in ["search_terms", "search_lengths"] {
        if let Err(error) = print_btrees(&db, table) {
            println!("dbstat unavailable for {table}: {error}; database page count: {pages}");
        }
    }
}
