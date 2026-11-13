use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::watch_sync::WatchSyncError;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct FakeBuilder {
    answer: Option<Result<usize, WatchSyncError>>,
    roots: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, root: &Path) -> Option<Result<usize, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.answer.clone()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

fn builder(answer: Option<Result<usize, WatchSyncError>>) -> FakeBuilder {
    FakeBuilder { answer, roots: Mutex::new(Vec::new()) }
}

#[test]
fn sync_returns_the_changed_file_count() {
    let builder = builder(Some(Ok(5)));
    assert_eq!(BuilderFreshSync::new(&builder).sync_now(Path::new("/fresh/root")), Ok(5));
}

#[test]
fn missing_builder_maps_to_no_builder() {
    let builder = builder(None);
    assert_eq!(BuilderFreshSync::new(&builder).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::NoBuilder));
}

#[test]
fn lock_unavailable_maps_to_lock_contended_with_the_message() {
    let builder = builder(Some(Err(WatchSyncError::LockUnavailable("writer holds lock: Ω".into()))));
    assert_eq!(BuilderFreshSync::new(&builder).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::LockContended("writer holds lock: Ω".into())));
}

#[test]
fn failure_maps_to_failed_with_the_message() {
    let builder = builder(Some(Err(WatchSyncError::Failed("sync failed: Ω".into()))));
    assert_eq!(BuilderFreshSync::new(&builder).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::Failed("sync failed: Ω".into())));
}

#[test]
fn sync_passes_the_root_unchanged_to_the_builder() {
    let builder = builder(Some(Ok(5)));
    let _ = BuilderFreshSync::new(&builder).sync_now(Path::new("/fresh/root/../other"));
    assert_eq!(*builder.roots.lock().unwrap(), [PathBuf::from("/fresh/root/../other")]);
}
