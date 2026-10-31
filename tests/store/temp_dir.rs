//! `TempDir`: a fresh folder for one test, removed when dropped.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// A new empty folder under the system temp folder, named after the test, the process and a counter.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// Create the folder; `label` names the test.
    pub fn new(label: &str) -> TempDir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "tessera-store-it-{label}-{}-{n}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create the test folder");
        TempDir { path }
    }

    /// The index file inside the folder, `.codegraph/tessera.db`.
    pub fn index(&self) -> PathBuf {
        self.path
            .join(".codegraph")
            .join(tessera::store::location::DATABASE_FILENAME)
    }

    /// A path inside the folder.
    pub fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
