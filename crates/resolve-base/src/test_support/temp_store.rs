//! `TempStore`: a writer store and a project root in a fresh temp folder, removed on drop. Test-only.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::store::Store;

/// A fresh folder holding `root/` (the project, empty until a test writes files) and `index/tessera.db` (a writer
/// store), so the index never shows up among the project's directories. Named after the process and a counter so
/// parallel tests never share one.
pub(crate) struct TempStore {
    dir: PathBuf,
    pub(crate) store: Store,
}

impl TempStore {
    pub(crate) fn new(label: &str) -> TempStore {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "tessera-resolve-{label}-{}-{n}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root")).expect("create the project root");
        let dir = dir.canonicalize().expect("canonicalize the temp folder");
        let store =
            Store::open_writer(&dir.join("index").join("tessera.db")).expect("open the store");
        TempStore { dir, store }
    }

    /// The project root.
    pub(crate) fn root(&self) -> PathBuf {
        self.dir.join("root")
    }

    /// Writes `content` at the project-relative `path`, creating its folders.
    pub(crate) fn write(&self, path: &str, content: &str) {
        let full = self.root().join(path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create the folders");
        }
        std::fs::write(full, content).expect("write the file");
    }
}

impl Drop for TempStore {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
