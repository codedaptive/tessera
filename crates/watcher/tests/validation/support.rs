//! Throwaway folders and a started watcher for the watcher's validation tests. `temp_tree`, `write` and `watch`
//! mirror the same helpers in crates/tessera/tests/sync/support.rs.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::Once;
use std::time::Duration;

use ::shared::test_support::TempDir;
use ::watcher::ChangeSet;
use ::watcher::FileWatcher;
use ::watcher::WatchOptions;
use ::watcher::WatchProbe;
static GIT_ENV: Once = Once::new();

/// Hang guard for real file events under machine load, not a delivery or sync bound under test. A loaded
/// FSEvents service can deliver nothing for over a minute; waits return as soon as their event arrives.
pub const FILE_EVENT_HANG_GUARD: Duration = Duration::from_secs(600);

/// A temp folder removed on drop.
pub struct TempTree {
    pub root: PathBuf,
    _dir: TempDir,
}

/// A fresh empty folder, canonical (macOS temp folders sit behind a symlink, and the watcher reports real paths).
/// Also points git at the null device once per process: an empty global config without a scratch file to own.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        std::env::set_var("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let dir = TempDir::new(&format!("sync-{name}"));
    TempTree { root: dir.path.clone(), _dir: dir }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// A watcher on `root` with `debounce`, the policy fixed to "on" whatever the machine's environment says, and its
/// change sets delivered on the returned channel.
pub fn watch(root: &Path, debounce: Duration) -> (FileWatcher, Receiver<ChangeSet>) {
    let (send, sets) = mpsc::channel();
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let options = WatchOptions { debounce, probe, ..WatchOptions::default() };
    let watcher = FileWatcher::start(root, options, move |set| {
        let _ = send.send(set);
    })
    .unwrap();
    (watcher, sets)
}

/// The paths a change set asks to read again (`added` and `changed`), sorted. macOS's create flag is only a hint
/// (see `ChangeSet`), so live tests check this union rather than which list a path landed in.
pub fn read_again(set: &ChangeSet) -> Vec<String> {
    let mut paths: Vec<String> = set.added.iter().chain(&set.changed).cloned().collect();
    paths.sort();
    paths
}

/// The next change set, waited on (never slept for) under `FILE_EVENT_HANG_GUARD`, not a delivery bound.
pub fn next(sets: &Receiver<ChangeSet>) -> ChangeSet {
    sets.recv_timeout(FILE_EVENT_HANG_GUARD).expect("a change set before the file-event hang guard expires")
}
