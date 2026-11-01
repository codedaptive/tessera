use std::sync::Arc;

use super::builder_test_support::{has_node, idle_shared, indexed_repo, write, OtherProcess};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::sync_job::sync_job;
use crate::server::writer::REBUILD_LOCK_FILE;
use crate::store::location::database_path;
use crate::store::Store;
use crate::sync::{JobKind, QueuedJob, WatchSyncError};

fn job(kind: JobKind, root: &str, paths: &[&str]) -> QueuedJob {
    let paths = paths.iter().map(|p| p.to_string()).collect();
    QueuedJob { id: "x".into(), kind, root: root.into(), paths, attempt: 0, not_before_ms: 0 }
}

/// `root` indexed and held writable by `shared`, as an open job leaves it (no watcher).
fn held(name: &str) -> (Arc<super::service_shared::ServiceShared>, std::path::PathBuf, String) {
    let (shared, _) = idle_shared(name);
    let root = indexed_repo(&format!("{name}-repo"));
    let key = root.to_string_lossy().into_owned();
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    hold.owner = true;
    hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
    shared.lock().holds.insert(key.clone(), hold);
    (shared, root, key)
}

#[test]
fn a_watch_sync_syncs_the_paths_it_names_and_a_sync_the_whole_tree() {
    let (shared, root, key) = held("sync-job");
    write(&root, "src/a.rs", "pub fn a() {}\npub fn a2() {}\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    let named = sync_job(&shared, &job(JobKind::WatchSync, &key, &["src/a.rs"])).unwrap();
    assert_eq!((named.modified.clone(), named.added.clone()), (vec!["src/a.rs".to_string()], vec![]));
    assert!(has_node(&root, "src/a.rs", "a2"));
    let whole = sync_job(&shared, &job(JobKind::Sync, &key, &[])).unwrap();
    assert_eq!(whole.added, ["src/b.rs"]);
}

#[test]
fn a_released_hold_refuses_and_a_rebuild_in_progress_is_contention() {
    let (shared, root, key) = held("sync-job-refused");
    let other = OtherProcess::start();
    other.holds(&root, REBUILD_LOCK_FILE);
    let busy = sync_job(&shared, &job(JobKind::CatchUp, &key, &[]));
    assert!(matches!(busy, Err(WatchSyncError::LockUnavailable(_))), "{busy:?}");
    shared.lock().holds.get_mut(&key).unwrap().closed = true;
    assert_eq!(
        sync_job(&shared, &job(JobKind::Sync, &key, &[])),
        Err(WatchSyncError::Failed(format!("{key} was released by the index builder")))
    );
}
