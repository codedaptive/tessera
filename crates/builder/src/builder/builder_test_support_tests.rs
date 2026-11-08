use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::builder_test_support::{indexed_repo, recorded, repo, Recorder};

#[test]
fn the_state_folder_is_owned_by_the_last_options_clone_not_the_fixture_stack_frame() {
    let (path, options) = {
        let fixture = recorded("cleanup-state-owner", Duration::from_secs(1));
        (fixture.options.state_dir.clone(), fixture.options.clone())
    };
    let _cleanup = ::shared::test_support::TempDir { path: path.clone() };
    assert!(path.is_dir(), "service options must keep their state folder alive");
    drop(options);
    assert!(!path.exists(), "the last options clone must remove its state folder");
}

#[test]
fn wait_until_waits_for_an_item_and_returns_when_it_is_already_present() {
    let recorder = Recorder::new();
    let (checking, checked) = mpsc::channel();
    let writer = {
        let recorder = recorder.clone();
        thread::spawn(move || {
            checked.recv().unwrap();
            recorder.push(42);
        })
    };

    recorder.wait_until(|items| {
        if items.is_empty() {
            checking.send(()).unwrap();
        }
        items.contains(&42)
    });
    assert_eq!(recorder.all(), vec![42]);
    writer.join().unwrap();

    recorder.wait_until(|items| items.contains(&42));
    assert_eq!(recorder.all(), vec![42]);
}

#[test]
fn repository_helpers_return_owning_guards() {
    for root in [repo("cleanup-repo-owner"), indexed_repo("cleanup-indexed-owner")] {
        let path = root.to_path_buf();
        let _cleanup = ::shared::test_support::TempDir { path: path.clone() };
        assert!(root.join("src/a.rs").is_file(), "the helper must not drop its guard before returning");
        drop(root);
        assert!(!path.exists());
    }
}
