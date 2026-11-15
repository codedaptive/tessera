use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;
use std::sync::Arc;

struct FakeBuilder(u8);

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<usize, ::watch_sync::WatchSyncError>> {
        Some(Ok(usize::from(self.0)))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn new_retains_the_given_builder_not_another_builder() {
    let first: Arc<dyn ProjectBuilder> = Arc::new(FakeBuilder(1));
    let second: Arc<dyn ProjectBuilder> = Arc::new(FakeBuilder(2));
    let handle = BuilderFreshSync::new(first.clone());

    assert!(Arc::ptr_eq(&handle.builder, &first));
    assert!(!Arc::ptr_eq(&handle.builder, &second));
}
