//! The killed-build fixture `discard_abandoned_index`'s tests start from: real lock files and a real SQLite database.

pub(super) mod integration {
    use std::path::Path;

    use host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
    use shared::test_pids::dead_pid;

    use super::super::is_unfinished_index_tests::integration::index_with_state;

    /// Writes a record naming `pid` to `lock_file` of `root`.
    fn put_lock(root: &Path, lock_file: &str, pid: u32) {
        let record = format!("{{\"pid\":{pid},\"mode\":\"rebuild\",\"startedAt\":1}}\n");
        std::fs::write(writer_pid_path(root, lock_file), record).unwrap();
    }

    /// Makes `root` a checkout whose build was killed: a `.git` entry, an index left at "indexing" and a `rebuild.pid`
    /// naming a dead process.
    pub(in super::super) fn killed_build(root: &Path) {
        std::fs::create_dir_all(root.join(".git")).unwrap();
        index_with_state(root, Some("indexing"));
        put_lock(root, REBUILD_LOCK_FILE, dead_pid());
    }
}
