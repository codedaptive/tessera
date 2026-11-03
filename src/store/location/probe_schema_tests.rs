//! Read-only probing leaves rollback-mode files unchanged and preserves a live writer's locks.

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use crate::store::test_dir::TestDir;
use rusqlite::Connection;

#[test]
fn read_only_probe_does_not_switch_journal_mode_or_rewrite_a_tableless_file() {
    let root = TestDir::new("probe-readonly");
    let path = root.join("fixture.db");
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert_eq!(probe_schema(&path), SchemaProbeResult::NoSchema);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    assert!(!root.join("fixture.db-wal").exists());
    assert!(!root.join("fixture.db-shm").exists());
    std::fs::remove_file(&path).unwrap();
}

#[cfg(unix)]
#[test]
fn probing_all_public_predicates_preserves_a_live_store_writers_posix_lock() {
    use super::{database_path, has_foreign_db_file, has_schemaless_db, is_initialized};
    use crate::store::Store;
    use rusqlite::ErrorCode;
    use std::process::Command;
    use std::time::Duration;

    if let Some(path) = std::env::var_os("TESSERA_LOCATION_LOCK_CHILD") {
        let connection = Connection::open(path).unwrap();
        connection.busy_timeout(Duration::ZERO).unwrap();
        // Exclusive WAL locking mode requires the database-file lock, not only a shm writer lock.
        let acquire = connection.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE");
        if std::env::var_os("TESSERA_LOCATION_EXPECT_LOCKED").is_some() {
            let error = acquire.expect_err("the parent must still hold its database-file lock");
            assert!(matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
            ));
        } else {
            acquire.expect("the dropped parent writer must release its lock");
        }
        return;
    }

    let root = TestDir::new("probe-live-lock");
    let path = database_path(root.path());
    let live = Store::open_writer(&path).unwrap();
    let check_from_another_process = |locked: bool| {
        // The child runs only this test's inspection branch. output() waits and reaps it, and
        // closing a descriptor in that separate process cannot release the parent's POSIX locks.
        let mut child = Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", "store::location::probe_schema_tests::probing_all_public_predicates_preserves_a_live_store_writers_posix_lock", "--nocapture"]);
        child.env("TESSERA_LOCATION_LOCK_CHILD", &path);
        child.env_remove("TESSERA_LOCATION_EXPECT_LOCKED");
        if locked {
            child.env("TESSERA_LOCATION_EXPECT_LOCKED", "1");
        }
        let output = child.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "child stdout: {stdout}; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            stdout.contains("1 passed"),
            "the exact child test must run: {stdout}"
        );
    };
    check_from_another_process(true);
    assert!(is_initialized(root.path()));
    assert!(!has_schemaless_db(root.path()));
    assert!(!has_foreign_db_file(root.path()));
    check_from_another_process(true);
    assert_eq!(live.counts().unwrap().nodes, 0);
    drop(live);
    check_from_another_process(false);
}
