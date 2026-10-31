//! Throwaway trees and git repos for the discovery tests, built per test under the system temp folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;

use tessera::extract::{scan_directory, ScanConfig};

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

/// A fresh empty folder. Also points git at an empty global config, once per process, so the machine's own
/// excludes, hooks or default branch cannot change what a test sees.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        let empty = std::env::temp_dir().join(format!("tessera-discovery-gitconfig-{}", std::process::id()));
        fs::write(&empty, "").unwrap();
        std::env::set_var("GIT_CONFIG_GLOBAL", &empty);
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!("tessera-discovery-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    // The canonical path, since git prints canonical paths (macOS temp folders sit behind a symlink).
    TempTree { root: fs::canonicalize(&root).unwrap() }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// Runs git in `cwd` with a test identity and local-path submodules allowed; panics when it fails.
pub fn git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "protocol.file.allow=always", "-c", "init.defaultBranch=main"])
        .args(args)
        .current_dir(cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} in {}", cwd.display());
}

/// `git init`, add everything, commit (empty allowed): the fork tests' `makeRepo`.
pub fn make_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "init", "--allow-empty"]);
}

/// `scan_directory` with `config`, sorted.
pub fn scan(root: &Path, config: &ScanConfig) -> Vec<String> {
    let mut files = scan_directory(root, config);
    files.sort();
    files
}

/// A config with only `include_ignored`.
pub fn include_ignored(patterns: &[&str]) -> ScanConfig {
    ScanConfig { include_ignored: patterns.iter().map(|p| p.to_string()).collect(), ..Default::default() }
}
