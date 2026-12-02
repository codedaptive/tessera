//! `Store::with_cold_build`: run a cold build inside the Kit's bulk-write bracket.

use persistence_kit::Storage;

use crate::database::base::bracket_error::bracket_error;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::overlay::now_millis::now_millis;

impl Store {
    /// Run `build` once inside `Storage::with_bulk_writes`, on a writer only (a reader gets `StoreError::ReadOnly`,
    /// writes nothing and `build` never runs). Before the bracket opens it makes one write of its own: the incomplete
    /// mark (`Store::begin_index_job`, server spec rule 56), its own commit; when that write fails its error is
    /// returned and `build` never runs. It never clears the mark: `build` does, by calling `Store::finish_index_job`
    /// as its last write when the job really finished, since only `build` knows that. A build that errors, panics,
    /// returns without finishing or is killed leaves the mark set.
    ///
    /// The Kit raises the WAL auto-checkpoint bound for the build, so its many commits fold into few checkpoints,
    /// then restores the bound and runs its TRUNCATE checkpoint, also when `build` fails: the WAL ends at zero bytes
    /// unless another connection holds a read snapshot, which stops the checkpoint short with the call still `Ok` (as
    /// `Store::fold_wal`). `build`'s value or its own error is returned; a bracket that fails to open or close returns
    /// `StoreError::Kit`. A panic in `build` unwinds through the Kit's bracket, which closes it on the way out (bound
    /// restored, TRUNCATE checkpoint run) and lets the panic carry on unchanged.
    ///
    /// Call it outside any write transaction: the closing checkpoint fails inside the calling thread's own open
    /// transaction. A commit that fails inside the bracket makes `write_transaction` replace the store's connection
    /// (`Store::reconnect`); the bracket keeps its handle on the old connection and closes there, so any later write
    /// `build` makes runs on the new connection at the default auto-checkpoint. This method does not stop `build` after
    /// a write error: `build` decides, and an error it returns is returned as it is. The index build that runs inside
    /// it ends on a failed write during extraction, but after a failed resolve commit it carries on, reports the
    /// failure in its result, and makes its closing writes on the new connection, ignoring their errors.
    pub fn with_cold_build<T>(
        &self,
        build: impl FnOnce(&Store) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        self.begin_index_job(now_millis())?;
        let mut build = Some(build);
        let mut outcome = None;
        let bracket = self.storage().with_bulk_writes(&mut || {
            let Some(build) = build.take() else {
                return Err(bracket_error("with_cold_build", "the build already ran"));
            };
            if outcome.insert(build(self)).is_err() {
                return Err(bracket_error("with_cold_build", "the build failed"));
            }
            Ok(())
        });
        match (bracket, outcome) {
            (_, Some(Err(err))) => Err(err),
            (Ok(()), Some(Ok(value))) => Ok(value),
            (Err(err), _) => Err(StoreError::Kit(err)),
            (Ok(()), None) => Err(StoreError::Kit(bracket_error(
                "with_cold_build",
                "the bracket did not run the build",
            ))),
        }
    }
}
