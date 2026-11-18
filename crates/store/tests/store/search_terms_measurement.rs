//! Measures a 200,000-node, 600,000-edge write and the SQLite space used by search-count B-trees.
//!
//! Uses `unsafe` for process CPU time (`getrusage`) and retired instructions (`proc_pid_rusage`):
//! std reads neither, and wall time alone cannot judge a change on a shared machine.
//!
//! Run once: `make zone-test-one DIR=crates/store/tests/store GROUP=integration CARGO_TEST_ARGS="--release -- --ignored --nocapture --test-threads=1 measure_the_search_terms_write"`.

use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};
use shared::{Edge, EdgeKind, FileRecord, Node};
use store::{Store, StoreBatch};

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

const FILES: usize = 4_000;
const NODES_PER_FILE: usize = 50;
const EDGES_PER_FILE: usize = 150;
const NAMES: usize = 20_000;

/// xorshift64*: a fixed sequence so each measurement uses the same data.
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

fn id(i: usize) -> String {
    let mut s = Sequence(i as u64 * 0x9E37_79B9_7F4A_7C15 + 1);
    format!("{:016x}{:016x}{:016x}{:016x}", s.next(), s.next(), s.next(), s.next())
}

fn file_path(f: usize) -> String {
    format!("src/module_{:03}/file_{f:05}.rs", f % 200)
}

/// User plus system CPU time for the process; run with one test thread.
fn cpu() -> Duration {
    // SAFETY: `getrusage` only writes the struct it is given, which is zeroed and owned here.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    let seconds = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1_000);
    seconds(usage.ru_utime) + seconds(usage.ru_stime)
}

/// Instructions retired by this process on macOS, or zero elsewhere.
#[cfg(target_os = "macos")]
fn instructions() -> u64 {
    // SAFETY: `proc_pid_rusage` only writes the struct it is given, which is zeroed and owned here.
    let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
    let buffer = (&mut info as *mut libc::rusage_info_v4).cast::<libc::rusage_info_t>();
    let done = unsafe { libc::proc_pid_rusage(std::process::id() as i32, libc::RUSAGE_INFO_V4, buffer) };
    if done == 0 { info.ri_instructions } else { 0 }
}

#[cfg(not(target_os = "macos"))]
fn instructions() -> u64 { 0 }

struct Spent {
    wall: Duration,
    cpu: Duration,
    instructions: u64,
}

impl Spent {
    fn of<T>(work: impl FnOnce() -> T) -> (T, Spent) {
        let (wall, cpu_before, instructions_before) = (Instant::now(), cpu(), instructions());
        let value = work();
        (value, Spent {
            wall: wall.elapsed(),
            cpu: cpu() - cpu_before,
            instructions: instructions() - instructions_before,
        })
    }

    fn total(self) -> String {
        format!("wall {:.2} s, cpu {:.2} s, {:.2} G instructions", self.wall.as_secs_f64(), self.cpu.as_secs_f64(), self.instructions as f64 / 1e9)
    }
}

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
