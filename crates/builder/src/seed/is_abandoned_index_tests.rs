//! Tests of `is_abandoned_index`. They write real lock files and a real SQLite database, so they are ZITs.

pub(super) mod integration {
    use std::path::Path;

    use host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
    use repo_state::git::temp_dir;
    use shared::test_pids::dead_pid;

    use super::super::is_abandoned_index;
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

    #[test]
    fn zit_is_abandoned_index_judges_a_killed_build() {
        let mut rows: Vec<(&str, fn(&Path), bool, bool)> = vec![
            ("killed build", |_| {}, false, true),
            ("dead writer.pid holder", |root| put_lock(root, WRITER_LOCK_FILE, dead_pid()), false, true),
            ("no rebuild.pid", |root| std::fs::remove_file(writer_pid_path(root, REBUILD_LOCK_FILE)).unwrap(), false, false),
            ("no .git", |root| std::fs::remove_dir(root.join(".git")).unwrap(), false, false),
            ("rebuild held", |_| {}, true, false),
            ("rebuild.pid is this process's", |root| put_lock(root, REBUILD_LOCK_FILE, std::process::id()), false, false),
            ("complete state", |root| index_with_state(root, Some("complete")), false, false),
            ("live writer.pid holder", |root| put_lock(root, WRITER_LOCK_FILE, std::process::id()), false, false),
        ];
        #[cfg(unix)]
        rows.push(("dangling .git link", |root| {
            std::fs::remove_dir(root.join(".git")).unwrap();
            std::os::unix::fs::symlink(root.join("missing"), root.join(".git")).unwrap();
        }, false, false));
        let mut failed = Vec::new();
        for (row, (name, tweak, held, expected)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("abandoned-index-{row}"));
            killed_build(&root);
            tweak(&root);
            let got = is_abandoned_index(&root, &|_| held);
            if got != expected {
                failed.push(format!("{name}: expected {expected}, got {got}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
