//! The size measurement for the design note (section 10): 200,000 nodes and 600,000 edges written one file per
//! batch, then lookups, a 3-level traversal through batched lookups, deletes, and reader opens with and without
//! the Kit's `open`. It prints its numbers; it asserts only that the store holds what was written.
//!
//! Run once: `make zone-test-one DIR=tests/store CARGO_TEST_ARGS="--release -- --ignored --nocapture"`.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
use tessera::shared::{Edge, EdgeKind};
use tessera::store::schema::store_schema;
use tessera::store::{Store, StoreBatch};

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

/// xorshift64*: a fixed, dependency-free sequence, so every run measures the same data.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Node `i`'s id: 64 hex digits, the shape of the fork's SHA-256 node ids.
fn id(i: usize) -> String {
    let mut s = Sequence(i as u64 * 0x9E37_79B9_7F4A_7C15 + 1);
    format!(
        "{:016x}{:016x}{:016x}{:016x}",
        s.next(),
        s.next(),
        s.next(),
        s.next()
    )
}

fn file_path(f: usize) -> String {
    format!("src/module_{:03}/file_{f:05}.rs", f % 200)
}

fn per_op(total: Duration, ops: usize) -> String {
    format!(
        "{:.1} µs/op ({} ops, {:.3} s)",
        total.as_secs_f64() * 1e6 / ops as f64,
        ops,
        total.as_secs_f64()
    )
}

/// Write every file as one batch; returns the elapsed time.
fn write_all(store: &Store, seq: &mut Sequence) -> Duration {
    let total = FILES * NODES_PER_FILE;
    let started = Instant::now();
    for f in 0..FILES {
        let path = file_path(f);
        let first = f * NODES_PER_FILE;
        let nodes: Vec<_> = (first..first + NODES_PER_FILE)
            .map(|i| {
                node(
                    &id(i),
                    &format!("name_{}", i % NAMES),
                    &path,
                    (i - first) as u32 * 10 + 1,
                )
            })
            .collect();
        let edges: Vec<Edge> = (0..EDGES_PER_FILE)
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
        let files = [file(&path, &format!("hash-{f}"))];
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &edges,
            references: &[],
            files: &files,
        };
        store.write_batch(&batch).expect("write a file");
    }
    started.elapsed()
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
    let write = write_all(&store, &mut seq);
    let counts = store.counts().expect("counts");
    let rows = counts.nodes + counts.edges + counts.files;
    println!(
        "write: {:.2} s for {} nodes, {} edges, {} files in {FILES} batches",
        write.as_secs_f64(),
        counts.nodes,
        counts.edges,
        counts.files
    );
    println!(
        "write: {:.1} µs/row, {:.0} rows/s, {:.1} ms/batch",
        write.as_secs_f64() * 1e6 / rows as f64,
        rows as f64 / write.as_secs_f64(),
        write.as_secs_f64() * 1e3 / FILES as f64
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
    let t = time(&mut seq, DELETES, FILES, |f| {
        store.delete_file_rows(&file_path(f)).expect("delete");
    });
    println!("delete_file_rows: {}", per_op(t, DELETES));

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
        .row_store()
        .begin_transaction()
        .expect("hold the write lock");
    let started = Instant::now();
    let reader = Store::open_reader(&dir.index()).expect("reader during a write");
    let reader_open = started.elapsed();
    reader
        .node_by_id(&id(total - 1))
        .expect("a reader reads during the write");
    println!(
        "reader open, no Kit open (writer holds a transaction): {:.2} ms",
        reader_open.as_secs_f64() * 1e3
    );
    let started = Instant::now();
    let blocked = kit(&dir.index(), 2.0).open(&store_schema());
    println!(
        "connection + Kit open (writer holds a transaction, busy timeout 2 s): {} after {:.2} s",
        if blocked.is_err() {
            "failed"
        } else {
            "succeeded"
        },
        started.elapsed().as_secs_f64()
    );
    writer.row_store().commit_transaction().expect("release");
}
