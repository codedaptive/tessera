//! Index requests through a client talking to a real builder child.

use std::path::Path;

use ::builder::{EnsureOutcome, InitAnswer};
use ::builder_process::BuilderClient;
use ::store::{location::database_path, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{client_options, index, writer_pid, BUILDER_NO_WATCH, LIMIT};
use crate::support::{temp_tree, write};
use crate::test_client::TestClient;

fn client(state: &Path) -> TestClient {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    TestClient::start(options)
}

fn hold(client: &BuilderClient, root: &str) {
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.to_string() });
    client.caught_up(root);
}

fn has_file(repo: &Path, path: &str) -> bool {
    Store::open_reader(&database_path(repo)).unwrap().file_by_path(path).unwrap().is_some()
}

#[test]
fn zit_init_builds_a_new_root_and_answers_when_done() {
    let tree = temp_tree("builder-init-new");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let guard = client(&tree.root.join("state"));
    let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap();

    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected a completed build: {answer:?}")
    };
    assert!(!schemaless_rebuilt);
    assert!(build.success);
    assert_eq!(build.files_indexed, 1);
    assert!(database_path(&repo).is_file());
    assert!(has_file(&repo, "src/a.rs"));
}

#[test]
fn zit_init_makes_the_folder_and_its_gitignore() {
    let tree = temp_tree("builder-init-folder");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let guard = client(&tree.root.join("state"));
    assert!(matches!(guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap(), InitAnswer::Built { .. }));

    let folder = repo.join(".codegraph");
    assert!(folder.is_dir());
    let ignore = std::fs::read_to_string(folder.join(".gitignore")).unwrap();
    assert!(ignore.lines().any(|line| line == "*"));
    assert!(ignore.lines().any(|line| line == "!.gitignore"));
}

#[test]
fn zit_init_on_an_initialized_root_answers_already_initialized() {
    let tree = temp_tree("builder-init-existing");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    store.set_metadata("init_test_marker", "preserved", 1).unwrap();
    store.close().unwrap();
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));

    assert_eq!(
        guard.client.as_ref().unwrap().init(&root).unwrap(),
        InitAnswer::AlreadyInitialized { root: root.clone() }
    );
    assert_eq!(guard.client.as_ref().unwrap().ensure(&root, None), EnsureOutcome::Ready { root });
    assert_eq!(Store::open_reader(&database_path(&repo)).unwrap().metadata("init_test_marker").unwrap().as_deref(), Some("preserved"));
}

#[test]
fn zit_init_leaves_a_database_that_is_not_an_index_untouched() {
    let cases = [("junk", b"hello".to_vec()), ("key-refused", vec![b'x'; 4096])];
    let mut failed = Vec::new();
    for (name, bytes) in cases {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(&format!("builder-init-{name}"));
            let repo = tree.root.join("repo");
            let folder = repo.join(".codegraph");
            let path = database_path(&repo);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, &bytes).unwrap();
            match name {
                "junk" => assert!(::store::location::has_foreign_db_file(&repo), "{name}"),
                "key-refused" => assert!(::store::location::has_key_refused_db_file(&repo), "{name}"),
                _ => unreachable!(),
            }
            let entries = || {
                let mut names: Vec<_> =
                    std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
                names.sort();
                names
            };
            let before = entries();
            let guard = client(&tree.root.join("state"));
            let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy());
            assert!(
                matches!(&answer, Err(WatchSyncError::Failed(msg)) if msg.contains(&path.display().to_string())),
                "{name}: {answer:?}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: database bytes changed");
            assert!(!folder.join(".gitignore").exists(), "{name}: .gitignore created");
            assert_eq!(entries(), before, "{name}: directory entries changed");
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn zit_init_rebuilds_a_database_left_without_its_schema() {
    let tree = temp_tree("builder-init-schemaless");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let path = database_path(&repo);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"").unwrap();
    assert!(::store::location::has_schemaless_db(&repo));
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().init(&repo.to_string_lossy()).unwrap();
    let InitAnswer::Built { build, schemaless_rebuilt } = answer else {
        panic!("expected a completed build: {answer:?}")
    };
    assert!(schemaless_rebuilt);
    assert!(build.success);
    assert_eq!(build.files_indexed, 1);
    assert!(has_file(&repo, "src/a.rs"));
    assert!(::store::location::is_initialized(&repo));
}

#[test]
fn zit_index_rebuilds_a_held_root_and_answers_when_done() {
    let tree = temp_tree("builder-index-held");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));
    let client = guard.client.as_ref().unwrap();
    hold(client, &root);
    assert_eq!(writer_pid(&repo), client.pid());
    write(&repo, "src/b.rs", "pub fn b() {}\n");

    let answer = client.index(&root).unwrap();
    assert!(answer.success);
    assert_eq!(answer.files_indexed, 2);
    assert!(has_file(&repo, "src/a.rs"));
    assert!(has_file(&repo, "src/b.rs"));
}

#[test]
fn zit_sync_reply_carries_the_full_sync_result() {
    let tree = temp_tree("builder-sync-result");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn old_a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));
    let client = guard.client.as_ref().unwrap();
    hold(client, &root);
    write(&repo, "src/a.rs", "pub fn changed_a() {}\n");
    write(&repo, "src/b.rs", "pub fn b() {}\n");

    let answer = client.sync_result(&root).unwrap().expect("held root returns a sync result");
    assert!(answer.success);
    assert!(!answer.cancelled);
    assert_eq!(answer.modified, ["src/a.rs"]);
    assert_eq!(answer.added, ["src/b.rs"]);
    assert!(answer.removed.is_empty());
    assert!(answer.failed.is_empty());
    assert!(has_file(&repo, "src/b.rs"));
    let store = Store::open_reader(&database_path(&repo)).unwrap();
    assert!(!store.nodes_by_name("changed_a").unwrap().is_empty());
    assert!(store.nodes_by_name("old_a").unwrap().is_empty());
}

#[test]
fn zit_remove_index_under_a_held_root_releases_it_and_removes_the_index() {
    let tree = temp_tree("builder-remove-index");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = client(&tree.root.join("state"));
    let client = guard.client.as_ref().unwrap();
    hold(client, &root);
    let pid = client.pid().unwrap();
    assert_eq!(writer_pid(&repo), Some(pid));

    assert!(client.remove_index(&root).unwrap());
    assert!(!repo.join(".codegraph").exists());
    assert_ne!(writer_pid(&repo), Some(pid));
    assert!(matches!(client.sync(&root), Err(WatchSyncError::NotHeld(_))));
}
