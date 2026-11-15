use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::watch_sync::WatchSyncError;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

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

fn builder(answer: Option<Result<usize, WatchSyncError>>) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { answer, roots: Mutex::new(Vec::new()) })
}

#[test]
fn sync_returns_the_changed_file_count() {
    let builder = builder(Some(Ok(5)));
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Ok(5));
}

#[test]
fn missing_builder_maps_to_no_builder() {
    let builder = builder(None);
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::NoBuilder));
}

#[test]
fn lock_unavailable_maps_to_lock_contended_with_the_message() {
    let builder = builder(Some(Err(WatchSyncError::LockUnavailable("writer holds lock: Ω".into()))));
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::LockContended("writer holds lock: Ω".into())));
}

#[test]
fn failure_maps_to_failed_with_the_message() {
    let builder = builder(Some(Err(WatchSyncError::Failed("sync failed: Ω".into()))));
    assert_eq!(BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root")), Err(FreshSyncError::Failed("sync failed: Ω".into())));
}

#[test]
fn sync_passes_the_root_unchanged_to_the_builder() {
    let builder = builder(Some(Ok(5)));
    let _ = BuilderFreshSync::new(builder.clone()).sync_now(Path::new("/fresh/root/../other"));
    assert_eq!(*builder.roots.lock().unwrap(), [PathBuf::from("/fresh/root/../other")]);
}

struct BlockingBuilder(Mutex<mpsc::Receiver<()>>);

impl ProjectBuilder for BlockingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<usize, WatchSyncError>> {
        let _ = self.0.lock().unwrap().recv();
        Some(Ok(1))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

struct PanickingBuilder;

impl ProjectBuilder for PanickingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<usize, WatchSyncError>> {
        panic!("builder panic");
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn zut_sync_within_reports_timeout_when_builder_does_not_answer() {
    let (sender, receiver) = mpsc::channel();
    let handle = BuilderFreshSync::new(Arc::new(BlockingBuilder(Mutex::new(receiver))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_millis(20)),
        Err(FreshSyncError::Failed("the index builder did not answer within 20 ms".into()))
    );
    drop(sender);
}

#[test]
fn zut_sync_within_returns_changed_file_count() {
    let handle = BuilderFreshSync::new(builder(Some(Ok(5))));

    assert_eq!(handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)), Ok(5));
}

#[test]
fn zut_sync_within_maps_missing_builder_to_no_builder() {
    let handle = BuilderFreshSync::new(builder(None));

    assert_eq!(handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)), Err(FreshSyncError::NoBuilder));
}

#[test]
fn zut_sync_within_maps_lock_unavailable_to_lock_contended() {
    let handle = BuilderFreshSync::new(builder(Some(Err(WatchSyncError::LockUnavailable("writer holds lock: Ω".into())))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)),
        Err(FreshSyncError::LockContended("writer holds lock: Ω".into()))
    );
}

#[test]
fn zut_sync_within_maps_other_errors_to_failed() {
    let handle = BuilderFreshSync::new(builder(Some(Err(WatchSyncError::Failed("sync failed: Ω".into())))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)),
        Err(FreshSyncError::Failed("sync failed: Ω".into()))
    );
}

#[test]
fn zut_sync_within_maps_builder_panic_to_failed() {
    let handle = BuilderFreshSync::new(Arc::new(PanickingBuilder));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_secs(30)),
        Err(FreshSyncError::Failed("sync failed".into()))
    );
}
