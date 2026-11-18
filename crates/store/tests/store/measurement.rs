//! The size measurement for the design note (section 10): 200,000 nodes and 600,000 edges written one file per
//! batch, then lookups, a 3-level traversal through batched lookups, deletes, and reader opens with and without
//! the Kit's `open`, and the cost of syncing one changed file (delete its rows, write its new ones). The
//! `measure_writes_*_files_per_batch` tests repeat the write with several files per batch, as the builder's
//! `write_bundles` gathers them. `measure_the_revision_bump` times what the revision counter adds to each write
//! transaction, and a full read of the node catalog. `measure_the_one_file_replace` sets a one-file sync in one
//! transaction (`replace_file_rows`) beside the same sync as a delete and a write. They print their numbers; they
//! assert only that the store holds what was written.
//!
//! The CPU time and instructions retired in each `Spent` come from `measure_support`, which carries the `unsafe`
//! calls that read them and says why.
//!
//! Run once, one test at a time so the timings do not overlap:
//! `make zone-test-one DIR=crates/store/tests/store CARGO_TEST_ARGS="--release -- --ignored --nocapture --test-threads=1"`.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, RowKey, SqliteStorage, Storage,
};
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Node;
use ::store::schema::store_schema;
use ::store::Store;
use ::store::StoreBatch;

use crate::measure_support::{file_path, id, Sequence, Spent};
use crate::rows::{file, node};
use crate::temp_dir::TempDir;

const FILES: usize = 4_000;
const NODES_PER_FILE: usize = 50;
const EDGES_PER_FILE: usize = 150;
/// Distinct names: about 10 nodes share each, as common method names do.
const NAMES: usize = 20_000;
const SAMPLES: usize = 1_000;
const TRAVERSALS: usize = 100;
const DELETES: usize = 100;
const OPENS: usize = 20;
/// One-file syncs timed on the full store.
const SYNCS: usize = 100;
/// Empty write transactions timed for the revision bump.
const BUMPS: usize = 1_000;
/// Rows per page of the full catalog read.
const CATALOG_PAGE: usize = 10_000;

fn per_op(total: Duration, ops: usize) -> String {
    format!(
        "{:.1} µs/op ({} ops, {:.3} s)",
        total.as_secs_f64() * 1e6 / ops as f64,
        ops,
        total.as_secs_f64()
    )
}

/// File `f`'s rows: its nodes, its edges (sources in the file, targets anywhere) and its record.
fn file_rows(f: usize, seq: &mut Sequence) -> (Vec<Node>, Vec<Edge>, FileRecord) {
    let total = FILES * NODES_PER_FILE;
    let path = file_path(f);
    let first = f * NODES_PER_FILE;
    let nodes = (first..first + NODES_PER_FILE)
        .map(|i| {
            node(
                &id(i),
                &format!("name_{}", i % NAMES),
                &path,
                (i - first) as u32 * 10 + 1,
            )
        })
        .collect();
    let edges = (0..EDGES_PER_FILE)
        .map(|e| Edge {
            source: id(first + e % NODES_PER_FILE),
            target: id(seq.below(total)),
            kind: if e % 5 == 0 {
                EdgeKind::References
            } else {
                EdgeKind::Calls
            },
            metadata: None,
            line: Some(e as u32 + 1),
            column: Some(4),
            provenance: None,
        })
        .collect();
    (nodes, edges, file(&path, &format!("hash-{f}")))
}

/// Write every file, `files_per_batch` files gathered into each batch as the builder's `write_bundles` gathers
/// them; returns the time spent, building the rows included.
fn write_all(store: &Store, seq: &mut Sequence, files_per_batch: usize) -> Spent {
    Spent::of(|| write_groups(store, seq, files_per_batch)).1
}

fn write_groups(store: &Store, seq: &mut Sequence, files_per_batch: usize) {
    for group in (0..FILES).collect::<Vec<_>>().chunks(files_per_batch) {
        let (mut nodes, mut edges, mut files) = (Vec::new(), Vec::new(), Vec::new());
        for &f in group {
            let (n, e, r) = file_rows(f, seq);
            nodes.extend(n);
            edges.extend(e);
            files.push(r);
        }
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &files,
        };
        store.write_batch(&batch).expect("write a batch");
    }
}

/// A sync of one changed file on the full store, `SYNCS` times: `delete_file_rows` then `write_batch` of its new
/// rows. Prints the delete, the write and the sum per file.
fn sync_one_file(store: &Store, seq: &mut Sequence) {
    let (mut delete, mut write) = (Spent::default(), Spent::default());
    for _ in 0..SYNCS {
        let f = seq.below(FILES);
        let (nodes, edges, record) = file_rows(f, seq);
        let (_, spent) = Spent::of(|| store.delete_file_rows(&file_path(f)).expect("delete"));
        delete = delete.add(spent);
        let files = [record];
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &files,
        };
        let (_, spent) = Spent::of(|| store.write_batch(&batch).expect("rewrite"));
        write = write.add(spent);
    }
    println!("one-file sync, delete: {}", delete.per_op_ms(SYNCS));
    println!("one-file sync, write: {}", write.per_op_ms(SYNCS));
    println!(
        "one-file sync, delete + write: {}",
        delete.add(write).per_op_ms(SYNCS)
    );
}

/// `DELETES` deletes of a random file's rows, each file at most once.
fn delete_files(store: &Store, seq: &mut Sequence) {
    let mut picked = HashSet::new();
    while picked.len() < DELETES {
        picked.insert(seq.below(FILES));
    }
    let (_, spent) = Spent::of(|| {
        for f in &picked {
            store.delete_file_rows(&file_path(*f)).expect("delete");
        }
    });
    println!("delete_file_rows: {}", spent.per_op_ms(DELETES));
}

/// The write measured with `files_per_batch` files per batch on a fresh store, then the one-file sync and the
/// deletes on the result.
fn measure_grouped(files_per_batch: usize) {
    let dir = TempDir::new("measure-grouped");
    let mut seq = Sequence(0x5EED);
    let store = Store::open_writer(&dir.index()).expect("open");
    let write = write_all(&store, &mut seq, files_per_batch);
    let counts = store.counts().expect("counts");
    println!(
        "write, {files_per_batch} files per batch: {} for {} nodes, {} edges, {} files in {} batches",
        write.total(),
        counts.nodes,
        counts.edges,
        counts.files,
        FILES.div_ceil(files_per_batch)
    );
    assert_eq!(counts.nodes, FILES * NODES_PER_FILE);
    sync_one_file(&store, &mut seq);
    delete_files(&store, &mut seq);
}

/// Time `ops` calls of `op`, each given a fresh random index below `range`.
fn time(seq: &mut Sequence, ops: usize, range: usize, mut op: impl FnMut(usize)) -> Duration {
    let picks: Vec<usize> = (0..ops).map(|_| seq.below(range)).collect();
    let started = Instant::now();
    for pick in picks {
        op(pick);
    }
    started.elapsed()
}

/// Callers of callers of callers of `start` through `edges_into`, one batched query per level; returns the nodes
/// reached.
fn callers_three_levels(store: &Store, start: &str) -> usize {
    let mut seen: HashSet<String> = HashSet::from([start.to_string()]);
    let mut frontier = vec![start.to_string()];
    for _ in 0..3 {
        let ids: Vec<&str> = frontier.iter().map(String::as_str).collect();
        let edges = store.edges_into(&ids, &[EdgeKind::Calls]).expect("callers");
        frontier = edges
            .into_iter()
            .map(|e| e.source)
            .filter(|s| seen.insert(s.clone()))
            .collect();
    }
    seen.len() - 1
}

fn kit(path: &std::path::Path, busy: f64) -> SqliteStorage {
    let backend = BackendConfiguration::Sqlite {
        path: path.to_str().expect("utf-8").into(),
        busy_timeout_secs: busy,
    };
    SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).expect("kit")
}

// slow: bulk measurement by design (200,000 nodes, 600,000 edges); ignored, run once on request.
#[test]
#[ignore]
fn measure_the_store_at_mootx01_scale() {
    let dir = TempDir::new("measure");
    let mut seq = Sequence(0x5EED);
    let store = Store::open_writer(&dir.index()).expect("open");
    let write = write_all(&store, &mut seq, 1);
    let counts = store.counts().expect("counts");
    let rows = counts.nodes + counts.edges + counts.files;
    println!(
        "write: {} for {} nodes, {} edges, {} files in {FILES} batches",
        write.total(),
        counts.nodes,
        counts.edges,
        counts.files
    );
    println!(
        "write (wall): {:.1} µs/row, {:.0} rows/s, {:.1} ms/batch",
        write.wall.as_secs_f64() * 1e6 / rows as f64,
        rows as f64 / write.wall.as_secs_f64(),
        write.wall.as_secs_f64() * 1e3 / FILES as f64
    );
    assert_eq!(counts.nodes, FILES * NODES_PER_FILE);
    assert!(counts.edges > FILES * EDGES_PER_FILE * 99 / 100);
    let size = std::fs::metadata(dir.index()).map(|m| m.len()).unwrap_or(0);
    println!("file: {:.1} MB (WAL not counted)", size as f64 / 1e6);

    let total = FILES * NODES_PER_FILE;
    let t = time(&mut seq, SAMPLES, total, |i| {
        assert!(store.node_by_id(&id(i)).expect("id").is_some())
    });
    println!("node_by_id: {}", per_op(t, SAMPLES));
    let t = time(&mut seq, SAMPLES, NAMES, |n| {
        assert!(!store
            .nodes_by_name(&format!("name_{n}"))
            .expect("name")
            .is_empty())
    });
    println!("nodes_by_name (~10 hits): {}", per_op(t, SAMPLES));
    let t = time(&mut seq, SAMPLES, FILES, |f| {
        assert_eq!(
            store.nodes_by_file(&file_path(f)).expect("file").len(),
            NODES_PER_FILE
        )
    });
    println!("nodes_by_file (50 hits): {}", per_op(t, SAMPLES));
    let t = time(&mut seq, SAMPLES, total, |i| {
        store.edges_out(&id(i), &[]).expect("out");
    });
    println!("edges_out (~3 hits): {}", per_op(t, SAMPLES));
    let t = time(&mut seq, SAMPLES, total, |i| {
        store.edges_in(&id(i), &[]).expect("in");
    });
    println!("edges_in (~3 hits): {}", per_op(t, SAMPLES));
    let mut reached = 0;
    let t = time(&mut seq, TRAVERSALS, total, |i| {
        reached += callers_three_levels(&store, &id(i))
    });
    println!(
        "3-level callers via edges_into: {}, {:.0} nodes reached on average",
        per_op(t, TRAVERSALS),
        reached as f64 / TRAVERSALS as f64
    );
    sync_one_file(&store, &mut seq);
    delete_files(&store, &mut seq);

    let started = Instant::now();
    for _ in 0..OPENS {
        Store::open_reader(&dir.index())
            .expect("reader")
            .close()
            .expect("close");
    }
    println!(
        "reader open, no Kit open (idle): {}",
        per_op(started.elapsed(), OPENS)
    );
    let started = Instant::now();
    for _ in 0..OPENS {
        kit(&dir.index(), 5.0)
            .open(&store_schema())
            .expect("kit open");
    }
    println!(
        "connection + Kit open (idle): {}",
        per_op(started.elapsed(), OPENS)
    );

    let writer = kit(&dir.index(), 5.0);
    writer.open(&store_schema()).expect("writer open");
    writer
        .transaction(IsolationLevel::Serializable, &mut |_| {
            measure_opens_during_a_write(&dir.index(), &id(total - 1));
            Ok(())
        })
        .expect("release");
}

/// A reader's open and read, and a Kit connection's blocked `open`, timed while a writer holds a transaction.
fn measure_opens_during_a_write(path: &std::path::Path, node_id: &str) {
    let started = Instant::now();
    let reader = Store::open_reader(path).expect("reader during a write");
    let reader_open = started.elapsed();
    reader
        .node_by_id(node_id)
        .expect("a reader reads during the write");
    println!(
        "reader open, no Kit open (writer holds a transaction): {:.2} ms",
        reader_open.as_secs_f64() * 1e3
    );
    let started = Instant::now();
    let blocked = kit(path, 2.0).open(&store_schema());
    println!(
        "connection + Kit open (writer holds a transaction, busy timeout 2 s): {} after {:.2} s",
        if blocked.is_err() {
            "failed"
        } else {
            "succeeded"
        },
        started.elapsed().as_secs_f64()
    );
}

// slow: bulk measurement by design (the full 200,000-node write); ignored, run once on request.
#[test]
#[ignore]
fn measure_writes_10_files_per_batch() {
    measure_grouped(10);
}

// slow: bulk measurement by design (the full 200,000-node write); ignored, run once on request.
#[test]
#[ignore]
fn measure_writes_50_files_per_batch() {
    measure_grouped(50);
}

// slow: bulk measurement by design (the full 200,000-node write); ignored, run once on request.
#[test]
#[ignore]
fn measure_writes_200_files_per_batch() {
    measure_grouped(200);
}

/// What the revision bump costs: `BUMPS` empty `write_batch` calls (`BEGIN IMMEDIATE`, the bump's read and upsert,
/// `COMMIT` of the pages the bump dirtied) against `BUMPS` empty transactions on a raw Kit connection (`BEGIN
/// IMMEDIATE`, `COMMIT` of nothing). The difference is the bump with its share of the commit, an upper bound for
/// what it adds to a batch that commits pages anyway.
fn measure_bumps(store: &Store, path: &std::path::Path) {
    let before = store.revision().expect("revision");
    let (_, store_side) = Spent::of(|| {
        for _ in 0..BUMPS {
            store
                .write_batch(&StoreBatch::default())
                .expect("an empty batch");
        }
    });
    assert_eq!(store.revision().expect("revision"), before + BUMPS as u64);
    let raw = kit(path, 5.0);
    let (_, bare) = Spent::of(|| {
        for _ in 0..BUMPS {
            raw.transaction(IsolationLevel::Serializable, &mut |_| Ok(()))
                .expect("an empty transaction");
        }
    });
    println!(
        "empty write_batch (begin, bump, commit): {}",
        store_side.per_op_ms(BUMPS)
    );
    println!(
        "empty raw Kit transaction (begin, commit): {}",
        bare.per_op_ms(BUMPS)
    );
    let ms = |d: Duration| d.as_secs_f64() * 1e3 / BUMPS as f64;
    println!(
        "revision bump: cpu {:.3} ms, {:.3} M instructions /batch",
        ms(store_side.cpu.saturating_sub(bare.cpu)),
        store_side.instructions.saturating_sub(bare.instructions) as f64 / 1e6 / BUMPS as f64
    );
}

/// The whole node catalog through a reader, `CATALOG_PAGE` rows a page.
fn measure_catalog(path: &std::path::Path, nodes: usize) {
    let reader = Store::open_reader(path).expect("reader");
    let ((read, pages), spent) = Spent::of(|| {
        let (mut read, mut pages, mut after) = (0, 0, 0);
        loop {
            let page = reader
                .node_catalog_after(after, CATALOG_PAGE)
                .expect("page");
            let Some(last) = page.last() else {
                return (read, pages);
            };
            after = last.row_id;
            read += page.len();
            pages += 1;
        }
    });
    assert_eq!(read, nodes);
    println!(
        "node catalog, {read} rows in {pages} pages: {}",
        spent.total()
    );
}

// slow: bulk measurement by design (the full 200,000-node write at 200 files per batch); ignored, run once on request.
#[test]
#[ignore]
fn measure_the_revision_bump() {
    let dir = TempDir::new("measure-revision");
    let mut seq = Sequence(0x5EED);
    let store = Store::open_writer(&dir.index()).expect("open");
    let write = write_all(&store, &mut seq, 200);
    let counts = store.counts().expect("counts");
    println!("write, 200 files per batch: {}", write.total());
    assert_eq!(counts.nodes, FILES * NODES_PER_FILE);
    sync_one_file(&store, &mut seq);
    measure_bumps(&store, &dir.index());
    measure_catalog(&dir.index(), store.counts().expect("counts").nodes);
}

/// A sync of one changed file on the full store in one transaction, `SYNCS` times: `replace_file_rows` with its
/// new rows. Prints the cost per file, to set beside `sync_one_file`'s delete + write in two transactions.
fn replace_one_file(store: &Store, seq: &mut Sequence) {
    let mut replace = Spent::default();
    for _ in 0..SYNCS {
        let f = seq.below(FILES);
        let (nodes, edges, record) = file_rows(f, seq);
        let files = [record];
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &files,
        };
        let path = file_path(f);
        let (report, spent) =
            Spent::of(|| store.replace_file_rows(&[&path], &batch).expect("replace"));
        assert_eq!(report.deleted_nodes, NODES_PER_FILE);
        replace = replace.add(spent);
    }
    println!(
        "one-file sync, replace_file_rows (one transaction): {}",
        replace.per_op_ms(SYNCS)
    );
}

// slow: bulk measurement by design (the full 200,000-node write at 200 files per batch); ignored, run once on request.
#[test]
#[ignore]
fn measure_the_one_file_replace() {
    let dir = TempDir::new("measure-replace");
    let mut seq = Sequence(0x5EED);
    let store = Store::open_writer(&dir.index()).expect("open");
    let write = write_all(&store, &mut seq, 200);
    println!("write, 200 files per batch: {}", write.total());
    assert_eq!(
        store.counts().expect("counts").nodes,
        FILES * NODES_PER_FILE
    );
    sync_one_file(&store, &mut seq);
    replace_one_file(&store, &mut seq);
    sync_one_file(&store, &mut seq);
    replace_one_file(&store, &mut seq);
}
