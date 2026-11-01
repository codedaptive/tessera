use std::time::Duration;

use super::builder_test_support::{indexed_repo, service};
use super::caught_up::caught_up;
use super::hold_root::hold_root;
use super::sync_root::sync_root;
use crate::server::writer::{read_writer_lock, WRITER_LOCK_FILE};
use crate::sync::WatchSyncError;

#[test]
fn stop_releases_every_hold_and_refuses_what_comes_after() {
    let (mut service, _) = service("service-stop");
    let root = indexed_repo("service-stop-repo");
    let key = root.to_string_lossy().into_owned();
    hold_root(&service.shared, &root);
    caught_up(&service.shared, &key);
    service.stop(Duration::from_secs(5));
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    assert!(service.shared.lock().holds.is_empty());
    assert!(service.threads.is_empty(), "both threads joined");
    assert_eq!(sync_root(&service.shared, &key), Err(WatchSyncError::Failed(format!("{key} is not held by the index builder"))));
    service.stop(Duration::ZERO);
}

#[test]
fn a_dropped_service_lets_its_roots_go() {
    let (service, _) = service("service-drop");
    let root = indexed_repo("service-drop-repo");
    hold_root(&service.shared, &root);
    caught_up(&service.shared, &root.to_string_lossy());
    assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_some());
    drop(service);
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
}
