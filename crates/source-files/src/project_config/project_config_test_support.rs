//! Test-only helpers for the project config tests: throwaway folders, config files and file times, and a lock for the
//! process-wide config cache.

use std::collections::HashMap;
use std::fs::{self, FileTimes};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;

use crate::extract::PROJECT_CONFIG_FILENAME;
use crate::shared::Language;

static CACHE_LOCK: Mutex<()> = Mutex::new(());
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Held by a test that depends on the process-wide cache, or that writes through the cache: the cache is shared, so
/// such tests run one at a time.
pub fn cache_lock() -> MutexGuard<'static, ()> {
    CACHE_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A folder under the system temp folder, unique to the test and removed on drop.
pub struct TempRoot {
    pub path: PathBuf,
}

impl TempRoot {
    pub fn new(name: &str) -> TempRoot {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("tessera-project-config-{}-{name}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempRoot { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// The config file's path under `root`.
pub fn config_path(root: &Path) -> PathBuf {
    root.join(PROJECT_CONFIG_FILENAME)
}

/// Writes `text` as the root's `codegraph.json`.
pub fn write_config(root: &Path, text: &str) {
    fs::write(config_path(root), text).unwrap();
}

/// Sets a file's modification time, so a test changes a config's mtime without waiting.
pub fn set_mtime(path: &Path, when: SystemTime) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_times(FileTimes::new().set_modified(when)).unwrap();
}

/// A file's modification time.
pub fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

/// Owned strings from string literals, in order.
pub fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// An extension map from pairs.
pub fn language_map(pairs: &[(&str, Language)]) -> HashMap<String, Language> {
    pairs.iter().map(|(ext, language)| (ext.to_string(), *language)).collect()
}
