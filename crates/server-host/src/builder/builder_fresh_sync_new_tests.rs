use super::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;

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
    let first = FakeBuilder(1);
    let second = FakeBuilder(2);
    let handle = BuilderFreshSync::new(&first);

    assert!(std::ptr::addr_eq(handle.builder, &first));
    assert!(!std::ptr::addr_eq(handle.builder, &second));
}
