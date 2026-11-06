//! `index_path`: where the store's index file goes inside a test's temp folder.

use std::path::PathBuf;

use tessera::shared::test_support::TempDir;

/// `.codegraph/tessera.db` inside `dir`, where a project's index lives.
pub fn index_path(dir: &TempDir) -> PathBuf {
    dir.join(".codegraph")
        .join(tessera::store::location::DATABASE_FILENAME)
}
