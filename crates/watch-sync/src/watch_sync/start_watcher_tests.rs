use super::watch_sync_test_support::{scripted, started};
use super::start_watcher::start_watcher;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn starts_a_second_watcher_on_the_drivers_root() {
    let root = temp_dir("start-watcher");
    let (runner, _, _) = scripted(vec![], None);
    let (sync, _) = started(&root, runner);
    let watcher = start_watcher(&sync.shared).unwrap();
    assert!(watcher.is_active());
}
