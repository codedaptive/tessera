//! `sync_in_process`: one `--fresh` sync, run in this process under the writer lock (fork 4fdda779 cli.ts:102-132,
//! the writable instance's `sync`).

use super::fresh_sync_failure::FreshSyncFailure;
use ::host_lock::writer::{
    read_index_identity_at_database, release_writer_lock_at_path, try_acquire_writer_lock_at_path,
    WriterAcquire, WRITER_LOCK_FILE,
};
use ::index::{sync_project_index, IndexOptions};
use ::repo_state::GitVcs;
use ::shared::git::canonical_with_missing_tail;
use ::store::location::database_path;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long the sync's store waits on a busy database.
const STORE_BUSY_TIMEOUT: Duration = Duration::from_secs(30);

/// Releases the writer lock when the sync ends, whether it returned or unwound.
struct HeldWriterLock(PathBuf);

impl Drop for HeldWriterLock {
    fn drop(&mut self) {
        release_writer_lock_at_path(&self.0);
    }
}

/// Takes the index's writer lock and syncs the whole tree with git state. A lock another writer holds is
/// `LockContended`; a lock or sync error is `Failed` with its text. The machine server answers no sync request
/// (server-host `Session::dispatch` serves `codegraph/releaseProject` and MCP only), so the sync is never routed to
/// its builder, and the server is not asked to release the project first: while a builder holds the writer lock,
/// every round is `LockContended` until the bound.
pub(crate) fn sync_in_process(root: &Path) -> Result<(), FreshSyncFailure> {
    let db = canonical_with_missing_tail(&database_path(root));
    let acquired = try_acquire_writer_lock_at_path(root, &db.with_file_name(WRITER_LOCK_FILE), "sync", || {
        read_index_identity_at_database(&db)
    });
    let pid_path = match acquired {
        Ok(WriterAcquire::Acquired { pid_path, .. }) => pid_path,
        Ok(WriterAcquire::Taken { .. }) => return Err(FreshSyncFailure::LockContended),
        Err(error) => return Err(FreshSyncFailure::Failed(error.to_string())),
    };
    let _held = HeldWriterLock(pid_path);
    let git = GitVcs::default();
    let options = IndexOptions { git: Some(&git), ..IndexOptions::default() };
    sync_project_index(root, &db, &options, STORE_BUSY_TIMEOUT, &mut |_| {}, None)
        .map(|_| ())
        .map_err(|error| FreshSyncFailure::Failed(error.to_string()))
}
