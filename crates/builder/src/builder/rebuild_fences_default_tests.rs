use std::path::Path;

use super::RebuildFences;

fn must_not_release(root: &Path, file: &str) {
    panic!("a registry with no lease released {file} of {}", root.display());
}

// A new registry fences nothing, and its first lease gets serial 1.
#[test]
fn fence_default_fences_no_root() {
    let fences = RebuildFences::default();
    for root in ["/project", "/", "/project/nested", "relative"] {
        assert!(!fences.is_fenced(Path::new(root)), "{root}");
    }
    assert_eq!(fences.next_serial, 1);
}

// With no lease, release_all has nothing to end and releases no lock.
#[test]
fn fence_default_release_all_releases_nothing() {
    let mut fences = RebuildFences::default();
    fences.release = must_not_release;
    fences.release_all();
    assert!(!fences.is_fenced(Path::new("/project")));
}
