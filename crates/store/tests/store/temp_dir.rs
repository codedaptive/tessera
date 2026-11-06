//! `TempDir`: the shared test folder (`tessera::shared::test_support::TempDir`) with the store's index path.

use std::path::PathBuf;

use tessera::shared::test_support::TempDir as SharedTempDir;

/// A fresh folder for one test, removed when dropped; the folder itself is the shared `TempDir`.
pub struct TempDir(SharedTempDir);

impl TempDir {
    /// Create the folder; `label` names the test.
    pub fn new(label: &str) -> TempDir {
        TempDir(SharedTempDir::new(&format!("store-it-{label}")))
    }

    /// The index file inside the folder, `.codegraph/tessera.db`.
    pub fn index(&self) -> PathBuf {
        self.0
            .join(".codegraph")
            .join(tessera::store::location::DATABASE_FILENAME)
    }

    /// A path inside the folder.
    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
