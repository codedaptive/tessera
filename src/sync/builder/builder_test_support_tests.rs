use std::time::Duration;

use super::builder_test_support::{indexed_repo, recorded, repo};

#[test]
fn the_state_folder_is_owned_by_the_last_options_clone_not_the_fixture_stack_frame() {
    let (path, options) = {
        let fixture = recorded("cleanup-state-owner", Duration::from_secs(1));
        (fixture.options.state_dir.clone(), fixture.options.clone())
    };
    let _cleanup = crate::shared::test_support::TempDir { path: path.clone() };
    assert!(path.is_dir(), "service options must keep their state folder alive");
    drop(options);
    assert!(!path.exists(), "the last options clone must remove its state folder");
}

#[test]
fn repository_helpers_return_owning_guards() {
    for root in [repo("cleanup-repo-owner"), indexed_repo("cleanup-indexed-owner")] {
        let path = root.to_path_buf();
        let _cleanup = crate::shared::test_support::TempDir { path: path.clone() };
        assert!(root.join("src/a.rs").is_file(), "the helper must not drop its guard before returning");
        drop(root);
        assert!(!path.exists());
    }
}
