use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::changes_since_index::changes_since_index;
use super::changes_since_index_options::ChangesSinceIndexOptions;
use super::engine_test_support::{built, put};
use super::pending_change_counts::PendingChangeCounts;
use crate::extract::ScanConfig;
use crate::store::Store;

// Independent count fixtures must not consume the fork's shared two-worker budget in parallel.
static PROBES: Mutex<()> = Mutex::new(());

const FILES: [(&str, &str); 4] = [
    ("a.rs", "pub fn a() {}\n"),
    ("b.rs", "pub fn b() {}\n"),
    ("c.rs", "pub fn c() {}\n"),
    ("keep/d.rs", "pub fn d() {}\n"),
];

// Five tracked files, so the candidates run a.rs first and z.rs last.
const RACE_FILES: [(&str, &str); 5] = [
    ("a.rs", "pub fn a() {}\n"),
    ("b.rs", "pub fn b() {}\n"),
    ("c.rs", "pub fn c() {}\n"),
    ("d.rs", "pub fn d() {}\n"),
    ("z.rs", "pub fn z() {}\n"),
];

fn reader(root: &Path) -> Store {
    Store::open_reader(&root.parent().unwrap().join("index.db")).unwrap()
}

fn counts(added: usize, modified: usize, removed: usize) -> PendingChangeCounts {
    PendingChangeCounts { added, modified, removed }
}

#[test]
fn an_edit_an_add_and_a_delete_are_counted_against_the_index() {
    let _probe = PROBES.lock().unwrap();
    let (root, _writer) = built("changes-since-index", &FILES);
    let store = reader(&root);
    let options = ChangesSinceIndexOptions::default();
    assert_eq!(changes_since_index(&root, &store, &options).unwrap(), Some(counts(0, 0, 0)));
    put(&root, "a.rs", "pub fn a() {}\npub fn a2() {}\n");
    put(&root, "c.rs", "");
    put(&root, "e.rs", "pub fn e() {}\n");
    put(&root, "f.rs", "pub fn f() {}\n");
    assert_eq!(changes_since_index(&root, &store, &options).unwrap(), Some(counts(2, 1, 1)));
}

#[cfg(unix)]
#[test]
fn discovery_settings_decide_what_is_removed_and_an_unreadable_file_is_not_counted() {
    use std::os::unix::fs::PermissionsExt;

    struct RestoreRead(std::path::PathBuf, std::fs::Permissions);
    impl Drop for RestoreRead {
        fn drop(&mut self) {
            std::fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }

    let _probe = PROBES.lock().unwrap();
    let (root, _writer) = built("changes-since-index-scope", &FILES);
    let store = reader(&root);
    put(&root, "b.rs", "pub fn changed_b() {}\n");
    let path = root.join("b.rs");
    let _restore = RestoreRead(path.clone(), std::fs::metadata(&path).unwrap().permissions());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0)).unwrap();
    let scan = ScanConfig { exclude: vec!["keep/".into()], ..ScanConfig::default() };
    assert!(crate::extract::scan_directory(&root, &scan).iter().any(|p| p == "b.rs"));
    assert!(crate::extract::read_bounded_source(&path).is_err(), "fixture must really be unreadable");
    let options = ChangesSinceIndexOptions { scan, ..ChangesSinceIndexOptions::default() };
    // Discovery keeps the regular unreadable file; only the excluded `keep/d.rs` is removed.
    assert_eq!(changes_since_index(&root, &store, &options).unwrap(), Some(counts(0, 0, 1)));
}

#[test]
fn a_tracked_file_replaced_by_a_directory_is_removed_by_discovery() {
    let _probe = PROBES.lock().unwrap();
    let (root, _writer) = built("changes-since-index-directory", &FILES);
    let store = reader(&root);
    std::fs::remove_file(root.join("b.rs")).unwrap();
    std::fs::create_dir_all(root.join("b.rs")).unwrap();
    let scan = ScanConfig { exclude: vec!["keep/".into()], ..ScanConfig::default() };
    let options = ChangesSinceIndexOptions { scan, ..ChangesSinceIndexOptions::default() };
    assert_eq!(changes_since_index(&root, &store, &options).unwrap(), Some(counts(0, 0, 2)));
}

#[test]
fn a_zero_bound_answers_unknown() {
    let _probe = PROBES.lock().unwrap();
    let (root, _writer) = built("changes-since-index-zero", &FILES);
    let store = reader(&root);
    let start = Instant::now();
    let reads = AtomicU64::new(0);
    let clock = || {
        assert_eq!(reads.fetch_add(1, Ordering::SeqCst), 0, "zero budget must stop at entry, not after discovery");
        start
    };
    let options = ChangesSinceIndexOptions { timeout: Duration::ZERO, clock: &clock, ..Default::default() };
    assert_eq!(changes_since_index(&root, &store, &options).unwrap(), None);
    assert_eq!(reads.load(Ordering::SeqCst), 1);
}

#[test]
fn a_bound_passed_mid_count_answers_unknown_and_one_not_reached_answers_the_counts() {
    let _probe = PROBES.lock().unwrap();
    let (root, _writer) = built("changes-since-index-clock", &FILES);
    let store = reader(&root);
    put(&root, "e.rs", "pub fn e() {}\n");
    let start = Instant::now();
    // Every read of the clock is one second later than the one before.
    let reads = AtomicU64::new(0);
    let clock = || start + Duration::from_secs(reads.fetch_add(1, Ordering::SeqCst) + 1);
    // The caller checks at entry and worker checkpoints; the short budget expires during the count.
    let short = ChangesSinceIndexOptions { timeout: Duration::from_secs(3), clock: &clock, ..Default::default() };
    assert_eq!(changes_since_index(&root, &store, &short).unwrap(), None);
    let long = ChangesSinceIndexOptions { timeout: Duration::from_secs(60), clock: &clock, ..Default::default() };
    assert_eq!(changes_since_index(&root, &store, &long).unwrap(), Some(counts(1, 0, 0)));
}

#[test]
fn a_discovered_file_gone_before_its_read_is_skipped_and_the_next_count_removes_it() {
    let _probe = PROBES.lock().unwrap();
    let (root, _writer) = built("changes-since-index-race", &RACE_FILES);
    let store = reader(&root);
    let start = Instant::now();
    let reads = AtomicU64::new(0);
    // Invocation 4 follows receipt of the initial progress and the first candidate's checkpoint, after discovery.
    // The worker can classify a.rs, but its next checkpoint blocks until the next receive, so z.rs is deleted before its read.
    let clock = || {
        if reads.fetch_add(1, Ordering::SeqCst) == 3 {
            std::fs::remove_file(root.join("z.rs")).unwrap();
        }
        start
    };
    let options = ChangesSinceIndexOptions { timeout: Duration::from_secs(60), clock: &clock, ..Default::default() };
    let first = changes_since_index(&root, &store, &options).unwrap();
    assert!(reads.load(Ordering::SeqCst) >= 4, "the deletion must happen at invocation 4, after discovery");
    assert_eq!(first, Some(counts(0, 0, 0)), "a discovered file that cannot be read is skipped, not removed");
    let next = changes_since_index(&root, &store, &ChangesSinceIndexOptions::default()).unwrap();
    assert_eq!(next, Some(counts(0, 0, 1)), "discovery no longer lists z.rs, so the next count removes it");
}

#[test]
fn counting_leaves_the_store_untouched() {
    let _probe = PROBES.lock().unwrap();
    let (root, writer) = built("changes-since-index-read-only", &FILES);
    let store = reader(&root);
    put(&root, "a.rs", "pub fn a() {}\npub fn a2() {}\n");
    put(&root, "e.rs", "pub fn e() {}\n");
    let before = (writer.revision().unwrap(), writer.file_hashes().unwrap(), writer.counts().unwrap());
    changes_since_index(&root, &store, &ChangesSinceIndexOptions::default()).unwrap();
    assert_eq!((writer.revision().unwrap(), writer.file_hashes().unwrap(), writer.counts().unwrap()), before);
}
