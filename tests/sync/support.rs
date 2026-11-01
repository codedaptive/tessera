//! Throwaway folders, git repos and a started watcher for the sync integration tests.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Once;
use std::time::Duration;

use tessera::sync::{ChangeSet, FileWatcher, WatchOptions, WatchProbe};

static NEXT: AtomicUsize = AtomicUsize::new(0);
static GIT_ENV: Once = Once::new();

/// A temp folder removed on drop.
pub struct TempTree {
    pub root: PathBuf,
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A fresh empty folder, canonical (macOS temp folders sit behind a symlink, and the watcher reports real paths).
/// Also points git at an empty global config once per process, so the machine's own config cannot change a test.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        let empty = std::env::temp_dir().join(format!("tessera-sync-gitconfig-{}", std::process::id()));
        fs::write(&empty, "").unwrap();
        std::env::set_var("GIT_CONFIG_GLOBAL", &empty);
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!("tessera-sync-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    TempTree { root: fs::canonicalize(&root).unwrap() }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// Copies the folder `from` to `to`, recursively (for the measurements' copy of `src/`).
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Runs git in `cwd` with a test identity; panics when it fails. Returns its trimmed stdout.
pub fn git(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "init.defaultBranch=main"])
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?} in {}: {}", cwd.display(), String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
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

/// The next change set, waited on (never slept for); fails the test after 5 seconds.
pub fn next(sets: &Receiver<ChangeSet>) -> ChangeSet {
    sets.recv_timeout(Duration::from_secs(5)).expect("a change set within 5 s")
}
