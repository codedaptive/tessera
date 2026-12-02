use super::{with_rebuild_locks, read_writer_lock, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use super::test_project::project;
use crate::control::ReleaseOutcome;
use ::shared::PROGRAM_NAME;
use std::cell::Cell;

#[test]
fn rit_fences_before_release_and_holds_writer_through_recreation_then_cleans_up() {
    let (_tmp, root) = project("rebuild-order", "repo");
    let released = Cell::new(false);
    let result = with_rebuild_locks(&root, |real| {
        assert_eq!(real, std::fs::canonicalize(&root).unwrap());
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().mode, "rebuild");
        assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_none());
        released.set(true); ReleaseOutcome::Released
    }, || {
        assert!(released.get());
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).unwrap().mode, "rebuild");
        assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_some());
        Ok(42)
    }).unwrap();
    assert_eq!(result, 42);
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_none());
    assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_none());
}

#[test]
fn rit_failed_release_refuses_before_writer_or_work_and_releases_the_fence() {
    let (_tmp, root) = project("rebuild-failed-release", "repo");
    let result = with_rebuild_locks(&root, |_| ReleaseOutcome::Failed,
        || -> Result<(), String> { panic!("must not rebuild"); }).unwrap_err();
    assert!(result.contains("did not confirm that it released"));
    assert!(result.contains(&format!("`{PROGRAM_NAME} daemon --stop`")));
    assert!(result.contains(&format!("`{PROGRAM_NAME} index`")));
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_none());
    assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_none());
}

#[test]
fn rit_a_live_fence_or_writer_is_never_deleted_or_rebuilt() {
    for file in [REBUILD_LOCK_FILE, WRITER_LOCK_FILE] {
        let (_tmp, root) = project("rebuild-held", "repo");
        let pid_path = super::writer_pid_path(&root, file);
        let raw = "{\"pid\":1,\"mode\":\"builder\",\"startedAt\":1}\n";
        std::fs::write(&pid_path, raw).unwrap();
        let released = Cell::new(false);
        let result = with_rebuild_locks(&root, |_| { released.set(true); ReleaseOutcome::NoServer },
            || -> Result<(), String> { panic!("must not rebuild"); }).unwrap_err();
        assert_eq!(released.get(), file == WRITER_LOCK_FILE);
        assert_eq!(std::fs::read_to_string(&pid_path).unwrap(), raw);
        if file == REBUILD_LOCK_FILE { assert_eq!(result, "Another index rebuild is already in progress."); }
        else { assert!(result.contains("writer lock held by PID 1"));
            assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_none()); }
    }
}

#[test]
fn rit_no_server_continues_and_a_build_error_still_releases_both_locks() {
    let (_tmp, root) = project("rebuild-error", "repo");
    let result = with_rebuild_locks(&root, |_| ReleaseOutcome::NoServer,
        || -> Result<(), String> { Err("build failed".into()) });
    assert_eq!(result.unwrap_err(), "build failed");
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_none());
    assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_none());
}

#[cfg(unix)]
#[test]
fn rit_cleanup_follows_the_locks_taken_at_the_root_when_the_root_is_retargeted() {
    // Deterministic drift: the root symlink is retargeted inside the work, after both locks are taken.
    let (tmp, a_root) = project("rebuild-retarget-a", "repo");
    let (_tmp_b, b_root) = project("rebuild-retarget-b", "repo");
    let link = tmp.join("linked");
    std::os::unix::fs::symlink(&a_root, &link).unwrap();
    let a_fence = super::writer_pid_path(&a_root, REBUILD_LOCK_FILE);
    let a_writer = super::writer_pid_path(&a_root, WRITER_LOCK_FILE);
    let b_fence = super::writer_pid_path(&b_root, REBUILD_LOCK_FILE);
    let b_writer = super::writer_pid_path(&b_root, WRITER_LOCK_FILE);
    let b_raw = format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", std::process::id());
    std::fs::write(&b_fence, &b_raw).unwrap();
    std::fs::write(&b_writer, &b_raw).unwrap();
    let result = with_rebuild_locks(&link, |_| ReleaseOutcome::Released, || {
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&b_root, &link).unwrap();
        Ok(())
    });
    assert_eq!(result, Ok(()));
    assert!(!a_fence.exists(), "the fence taken at the first root must be removed");
    assert!(!a_writer.exists(), "the writer taken at the first root must be removed");
    assert_eq!(std::fs::read_to_string(&b_fence).unwrap(), b_raw);
    assert_eq!(std::fs::read_to_string(&b_writer).unwrap(), b_raw);
}
