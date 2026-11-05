use std::time::Duration;

use super::builder_test_support::{repo, service};
use super::BuilderRequest;
use crate::server::writer::{read_writer_lock, REBUILD_LOCK_FILE};

// Fork service.ts:190-206; fences.ts:173-182.
#[test]
fn fence_stop_releases_the_rebuild_lock() {
    let root = repo("fence-stop");
    let (service, _) = service("fence-stop");
    service.handle(BuilderRequest::Fence { id: 1, root: root.to_string_lossy().into_owned(), kind: None });
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_some());
    service.stop(Duration::ZERO);
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    service.stop(Duration::ZERO);
}
