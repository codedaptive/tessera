//! Holds a real measurement in discovery, on a FIFO `.gitignore`, while shutdown runs.

use ::shared::test_repo::TempDir;
use ::store::Store;
use ::repo_state::changes_since_index;
use ::repo_state::end_freshness_measurements;
use ::index::index_repo;
use ::repo_state::ChangesSinceIndexOptions;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

// How long an early return is watched for while the worker is held. Correct shutdown never returns in it; the same
// bound as sync's end_freshness_measurements tests.
const WINDOW: Duration = Duration::from_millis(200);
const HANG: Duration = Duration::from_secs(10);

struct FifoCleanup(PathBuf);

impl Drop for FifoCleanup {
    fn drop(&mut self) {
        // Pair a blocked open before unlinking; an open that starts later sees no FIFO.
        let reader = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(&self.0);
        let writer = OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&self.0);
        let _ = std::fs::remove_file(&self.0);
        drop(writer);
        drop(reader);
    }
}

/// Whether a zero-timeout measurement of `root` samples its clock; it does not while shutdown is ending
/// measurements. A root other than the held one admits no second worker.
fn clock_sampled(root: &Path, reader: &Store) -> bool {
    let sampled = AtomicBool::new(false);
    let clock = || {
        sampled.store(true, Ordering::SeqCst);
        Instant::now()
    };
    assert!(changes_since_index(root, reader, &ChangesSinceIndexOptions {
        timeout: Duration::ZERO,
        clock: &clock,
        ..Default::default()
    }).unwrap().is_none());
    sampled.load(Ordering::SeqCst)
}

/// Proves `shutdown` ends a live measurement and settles its caller unknown, and watches for WINDOW that it does
/// not return while the worker is still held.
pub(crate) fn shutdown_settles_measurement(shutdown: impl FnOnce() + Send + 'static) {
    end_freshness_measurements();
    let tmp = TempDir::new("held-measurement");
    let root = tmp.join("project");
    let other = tmp.join("other");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(root.join("a.rs"), "pub fn a() {}\n").unwrap();
    let database = tmp.join("index.db");
    let writer = Store::open_writer(&database).unwrap();
    index_repo(
        &root,
        &writer,
        &IndexOptions { threads: 1, ..Default::default() },
        &mut NoSearchSink,
        &mut |_| {},
        None,
    ).unwrap();
    let fifo = root.join(".gitignore");
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let _cleanup = FifoCleanup(fifo.clone());
    let reader = Store::open_reader(&database).unwrap();
    let owner = std::thread::spawn(move || {
        changes_since_index(&root, &reader, &ChangesSinceIndexOptions {
            timeout: Duration::from_secs(60),
            ..Default::default()
        })
    });
    // A non-blocking writer open succeeds only once the worker's discovery has the FIFO open for reading.
    let deadline = Instant::now() + HANG;
    let fifo_writer = loop {
        match OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&fifo) {
            Ok(writer) => break writer,
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {},
            Err(error) => panic!("opening discovery FIFO failed: {error}"),
        }
        assert!(!owner.is_finished(), "no measurement worker reached discovery");
        assert!(Instant::now() < deadline, "discovery did not read the FIFO");
        std::thread::yield_now();
    };
    let (done_tx, done) = mpsc::channel();
    let stopper = std::thread::spawn(move || {
        shutdown();
        let _ = done_tx.send(());
    });
    let reader = Store::open_reader(&database).unwrap();
    let deadline = Instant::now() + HANG;
    while clock_sampled(&other, &reader) {
        assert!(done.try_recv().is_err() && !stopper.is_finished(), "shutdown returned without ending measurements");
        assert!(Instant::now() < deadline, "shutdown did not start ending measurements");
        std::thread::yield_now();
    }
    let deadline = Instant::now() + HANG;
    while !owner.is_finished() {
        assert!(Instant::now() < deadline, "the measurement caller was not settled");
        std::thread::yield_now();
    }
    assert_eq!(owner.join().unwrap().unwrap(), None, "shutdown settles the caller unknown");
    assert!(done.recv_timeout(WINDOW).is_err(), "shutdown returned while the measurement worker was still running");
    // A later discovery pass must not reopen the FIFO after this worker receives EOF.
    std::fs::remove_file(&fifo).unwrap();
    drop(fifo_writer);
    done.recv_timeout(HANG).expect("shutdown did not return after the worker was released");
    stopper.join().unwrap();
    assert!(clock_sampled(&other, &reader), "shutdown returned with measurements still ending");
}
