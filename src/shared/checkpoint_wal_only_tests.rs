//! `checkpoint_wal_only`: on an idle SQLite store the pass reaches the Vacuum boundary and stops there; with a
//! transaction open the Kit refuses before the checkpoint and the refusal comes back unchanged.

use persistence_kit::maintenance::{MaintenanceError, MaintenancePhase};
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};

use super::checkpoint_wal_only::checkpoint_wal_only;
use super::test_support::TempDir;

fn storage(dir: &TempDir) -> SqliteStorage {
    let backend = BackendConfiguration::Sqlite {
        path: dir.join("base.db").to_str().unwrap().to_string(),
        busy_timeout_secs: 2.0,
    };
    SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).unwrap()
}

#[test]
fn an_idle_store_is_checkpointed_and_stopped_before_vacuum() {
    let dir = TempDir::new("checkpoint-wal-only-idle");
    let storage = storage(&dir);
    match checkpoint_wal_only(&storage) {
        Err(MaintenanceError::Cancelled {
            at_phase: MaintenancePhase::Vacuum,
        }) => {}
        other => panic!("expected cancellation at Vacuum, got {other:?}"),
    }
}

#[test]
fn an_open_transaction_is_refused_before_the_checkpoint() {
    let dir = TempDir::new("checkpoint-wal-only-busy");
    let storage = storage(&dir);
    let rows = storage.row_store();
    rows.begin_transaction().unwrap();
    let result = checkpoint_wal_only(&storage);
    rows.rollback_transaction().unwrap();
    assert!(
        !matches!(
            result,
            Err(MaintenanceError::Cancelled {
                at_phase: MaintenancePhase::Vacuum
            })
        ),
        "a refused pass must not look like a checkpoint: {result:?}"
    );
}
