use super::with_released_index_writer;
use ::cli_support::ServeEnv;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::canonical_with_missing_tail;
use ::shared::test_support::TempDir;
use ::store::location::database_path;

#[test]
fn zit_invalid_state_is_rejected_before_locks_or_work() {
    let tmp = TempDir::new("cli-release-invalid-state");
    let env = ServeEnv { state_dir: Some("relative".into()), ..ServeEnv::default() };
    let db_path = canonical_with_missing_tail(&database_path(&tmp.path));
    let error = with_released_index_writer(&tmp.path, &db_path, &env, || -> std::io::Result<()> {
        panic!("invalid state must not reach index work");
    }).unwrap_err();
    assert!(error.to_string().contains("CODEGRAPH_STATE_DIR must be an absolute path"));
    assert!(!tmp.join(".codegraph").exists());
}

#[test]
fn zit_absent_server_runs_with_both_locks_and_work_errors_release_them() {
    let tmp = TempDir::new("cli-release-no-server");
    let env = ServeEnv { home: Some(tmp.join("home")), ..ServeEnv::default() };
    let db_path = canonical_with_missing_tail(&database_path(&tmp.path));
    let error = with_released_index_writer(&tmp.path, &db_path, &env, || -> std::io::Result<()> {
        assert!(read_writer_lock(&tmp.path, REBUILD_LOCK_FILE).is_some());
        assert!(read_writer_lock(&tmp.path, WRITER_LOCK_FILE).is_some());
        Err(std::io::Error::other("work failed"))
    }).unwrap_err();
    assert_eq!(error.to_string(), "work failed");
    assert!(read_writer_lock(&tmp.path, REBUILD_LOCK_FILE).is_none());
    assert!(read_writer_lock(&tmp.path, WRITER_LOCK_FILE).is_none());
    assert!(!tmp.join("home").exists());
}

#[cfg(unix)]
#[test]
fn zit_selected_target_failed_work_releases_fence_and_writer_where_taken() {
    // `.codegraph` is a symlink to the selected folder; the work relinks it to another folder, as a moved data
    // folder would be, and the cleanup must still remove both locks from the folder they were taken in.
    let tmp = TempDir::new("cli-release-retarget");
    let env = ServeEnv { home: Some(tmp.join("home")), ..ServeEnv::default() };
    let selected = tmp.join("selected");
    let retargeted = tmp.join("retargeted");
    let link = tmp.join(".codegraph");
    std::fs::create_dir_all(&selected).unwrap();
    std::fs::create_dir_all(&retargeted).unwrap();
    std::os::unix::fs::symlink(&selected, &link).unwrap();
    let db_path = canonical_with_missing_tail(&database_path(&tmp.path));
    let error = with_released_index_writer(&tmp.path, &db_path, &env, || -> std::io::Result<()> {
        assert!(selected.join(REBUILD_LOCK_FILE).is_file() && selected.join(WRITER_LOCK_FILE).is_file());
        std::fs::remove_file(&link)?;
        std::os::unix::fs::symlink(&retargeted, &link)?;
        Err(std::io::Error::other("work failed"))
    }).unwrap_err();
    assert_eq!(error.to_string(), "work failed");
    assert!(!selected.join(REBUILD_LOCK_FILE).exists(), "the fence was left in the folder it was taken in");
    assert!(!selected.join(WRITER_LOCK_FILE).exists(), "the writer was left in the folder it was taken in");
}
