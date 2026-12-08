//! Tests of `try_acquire_writer_lock_in` for a named folder: real lock files in a temp root.

use host_lock::writer::WriterAcquire;
use repo_state::git::temp_dir;

use super::{read_writer_lock_in, release_writer_lock_in, try_acquire_writer_lock_in};

#[test]
fn try_acquire_writer_lock_in_takes_the_lock_in_the_named_folder_only() {
    for lock_file in ["writer.pid", "rebuild.pid"] {
        let root = temp_dir("acquire-in");
        let taken = try_acquire_writer_lock_in(&root, Some("cg-alt"), "test", lock_file).unwrap();
        assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{lock_file}: {taken:?}");
        let path = std::fs::canonicalize(&root).unwrap().join("cg-alt").join(lock_file);
        assert!(path.is_file(), "{lock_file}: the lock is in the named folder");
        assert_eq!(read_writer_lock_in(&root, Some("cg-alt"), lock_file).map(|holder| holder.pid), Some(std::process::id()));
        assert!(!root.join(".codegraph").exists(), "{lock_file}: the default folder is never touched");
        release_writer_lock_in(&root, Some("cg-alt"), lock_file);
    }
}
