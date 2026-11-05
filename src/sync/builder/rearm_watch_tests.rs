use std::path::Path;

use crate::sync::git::test_dir::TestDir;

use super::test_service::TestService;
use super::builder_test_support::{fast_watch, indexed_repo, service_with, write, OtherProcess, Recorded};
use super::caught_up::caught_up;
use super::ensure_root::ensure_root;
use super::hold_root::hold_root;
use super::{BuilderFreshness, BuilderPush, BuilderToServer, EnsureOutcome};
use crate::server::writer::WRITER_LOCK_FILE;

/// The freshness states pushed after the first `from` messages.
fn states_after(sent: &[BuilderToServer], from: usize) -> Vec<BuilderFreshness> {
    sent.iter()
        .skip(from)
        .filter_map(|message| match message {
            BuilderToServer::Push(BuilderPush::Freshness { state }) => Some(state.clone()),
            _ => None,
        })
        .collect()
}

/// Moves `path`'s mtime one hour past its current one: the edits here keep the file's size (`a2` to `a3`), so only
/// the mtime keeps a rewrite in the same millisecond as the recorded one from passing as unchanged unread.
fn later(path: &Path) {
    let modified = std::fs::metadata(path).unwrap().modified().unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let times = std::fs::FileTimes::new().set_modified(modified + std::time::Duration::from_secs(3_600));
    file.set_times(times).unwrap();
}

fn parked_by_contention(state: &BuilderFreshness) -> bool {
    state.degraded_reason.as_deref().is_some_and(|reason| reason.contains("auto-sync disabled"))
}

/// Parks the watcher of the held `root` by lock contention: another live process takes `writer.pid`, so the
/// watch-sync jobs an edit (`body`) queues fail as `LockUnavailable` past the retry budget. That process is gone
/// again when this returns.
fn park(recorded: &Recorded, root: &Path, body: &str) {
    let from = recorded.sent.all().len();
    let other = OtherProcess::start();
    other.holds(root, WRITER_LOCK_FILE);
    write(root, "src/a.rs", body);
    later(&root.join("src/a.rs"));
    let parked = recorded.sent.wait_for(|sent| states_after(sent, from).iter().any(parked_by_contention));
    assert!(parked, "the contention parks the watcher");
}

/// A held root whose watcher is parked by contention.
fn parked(name: &str) -> (TestDir, TestService, Recorded) {
    let root = indexed_repo(&format!("{name}-repo"));
    let (service, recorded) = service_with(name, fast_watch);
    hold_root(&service.shared, &root);
    caught_up(&service.shared, &root.to_string_lossy());
    park(&recorded, &root, "pub fn a() {}\npub fn a2() {}\n");
    (root, service, recorded)
}

fn rearms(recorded: &Recorded, root: &Path) -> usize {
    let line = format!("Re-armed file watcher for {}; full catch-up pending.", root.to_string_lossy());
    recorded.logs.all().iter().filter(|l| **l == line).count()
}

#[test]
fn an_ensure_rearms_a_parked_watcher_and_one_parked_again_within_the_cooldown_is_not_rearmed() {
    let (root, service, recorded) = parked("rearm-ensure");
    let key = root.to_string_lossy().into_owned();
    let from = recorded.sent.all().len();
    assert_eq!(ensure_root(&service.shared, &key), EnsureOutcome::Ready { root: key.clone() });
    assert_eq!(rearms(&recorded, &root), 1);
    assert!(service.freshness(&root).unwrap().watching, "watching again");
    // The re-arm's full catch-up commits and clears the reason; then the watcher is parked again, well within 30 s.
    let cleared = |sent: &[BuilderToServer]| states_after(sent, from).iter().any(|s| s.watching && s.degraded_reason.is_none());
    assert!(recorded.sent.wait_for(cleared), "the catch-up after the re-arm commits");
    park(&recorded, &root, "pub fn a() {}\npub fn a3() {}\n");
    assert_eq!(ensure_root(&service.shared, &key), EnsureOutcome::Ready { root: key.clone() });
    assert_eq!(rearms(&recorded, &root), 1, "the watcher's cooldown holds the second re-arm");
    assert!(!service.freshness(&root).unwrap().watching, "still parked");
}

#[test]
fn a_caught_up_rearms_a_parked_watcher() {
    let (root, service, recorded) = parked("rearm-caught-up");
    caught_up(&service.shared, &root.to_string_lossy());
    assert_eq!(rearms(&recorded, &root), 1);
    assert!(service.freshness(&root).unwrap().watching);
}

#[test]
fn a_root_not_held_has_nothing_to_rearm() {
    let (service, recorded) = service_with("rearm-unheld", fast_watch);
    super::rearm_watch::rearm_watch(&service.shared, Path::new("/nowhere"));
    assert!(recorded.logs.all().is_empty());
}
