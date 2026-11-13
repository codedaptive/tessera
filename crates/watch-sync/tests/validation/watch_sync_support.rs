//! A `WatchSync` over a real watcher and a real store, for the watch-sync validation tests: the repository
//! cold-built into a store outside it, the store-backed runner (`sync_with_store`) with a switch that makes it report
//! a held writer lock, and waits on the syncs it commits (never sleeps). `has_node` and `live` mirror the
//! ones in crates/tessera/tests/sync/watch_sync_support.rs; this `live` keeps the lock switch, the degrade channel and
//! the call log that these tests use, which the measurement's copy there does not need.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ::store::Store;
use ::index::index_repo;
use ::watch_sync::sync_with_store;
use ::watcher::ChangeSet;
use ::index::IndexOptions;
use ::index::NoSearchSink;
use ::index::SyncResult;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
use ::watch_sync::WatchSync;
use ::watch_sync::WatchSyncError;
use ::watch_sync::WatchSyncOptions;

pub struct Live {
    pub sync: WatchSync,
    /// Each committed sync's result, as `on_synced` reports it.
    pub synced: Receiver<SyncResult>,
    pub degrades: Receiver<String>,
    /// Every change set the runner was given, in order.
    pub calls: Arc<Mutex<Vec<ChangeSet>>>,
    /// While set, the runner answers as if another process held the writer lock, without touching the store.
    pub held: Arc<AtomicBool>,
    pub db: PathBuf,
}

/// Cold-builds `repo` into `db`, then watches it with `debounce` and the policy fixed to "on".
pub fn live(repo: &Path, db: &Path, debounce: Duration) -> Live {
    let store = Store::open_writer(db).unwrap();
    index_repo(repo, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    let calls: Arc<Mutex<Vec<ChangeSet>>> = Arc::default();
    let held = Arc::new(AtomicBool::new(false));
    let (record, hold, root) = (calls.clone(), held.clone(), repo.to_path_buf());
    let runner = Box::new(move |changes: &ChangeSet, scope: Option<&_>| {
        record.lock().unwrap().push(changes.clone());
        if hold.load(Ordering::SeqCst) {
            return Err(WatchSyncError::LockUnavailable("writer lock held by another process".into()));
        }
        sync_with_store(&root, &store, changes, &IndexOptions::default(), scope, &mut NoSearchSink)
    });
    let (synced_tx, synced) = mpsc::channel();
    let (degraded_tx, degrades) = mpsc::channel();
    let (synced_tx, degraded_tx) = (Mutex::new(synced_tx), Mutex::new(degraded_tx));
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let on_degraded = Arc::new(move |reason: &str| {
        let _ = degraded_tx.lock().unwrap().send(reason.to_string());
    });
    let watch = WatchOptions { debounce, probe, on_degraded: Some(on_degraded), ..WatchOptions::default() };
    let options = WatchSyncOptions {
        watch,
        on_synced: Some(Arc::new(move |result: &SyncResult| {
            let _ = synced_tx.lock().unwrap().send(result.clone());
        })),
        ..WatchSyncOptions::default()
    };
    let sync = WatchSync::start(repo, options, runner).unwrap();
    Live { sync, synced, degrades, calls, held, db: db.to_path_buf() }
}

/// Waits until `holds` is true of a fresh reader on the store, checking after each committed sync; returns how
/// long that took. `limit` guards the wait; live tests use the file-event hang guard, not a measured sync bound.
pub fn until(live: &Live, limit: Duration, holds: impl Fn(&Store) -> bool) -> Duration {
    let began = Instant::now();
    loop {
        if holds(&Store::open_reader(&live.db).unwrap()) {
            return began.elapsed();
        }
        let left = limit.checked_sub(began.elapsed()).expect("the store did not follow in time");
        live.synced.recv_timeout(left).expect("the store did not follow in time");
    }
}

/// Whether the store indexes `path`.
pub fn indexed(store: &Store, path: &str) -> bool {
    store.file_by_path(path).unwrap().is_some()
}

/// Whether the store holds a node named `name` in `path`.
pub fn has_node(store: &Store, path: &str, name: &str) -> bool {
    store.nodes_by_file(path).unwrap().iter().any(|node| node.name == name)
}
