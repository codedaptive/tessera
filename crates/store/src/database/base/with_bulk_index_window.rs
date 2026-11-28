//! `Store::with_bulk_index_window`: run a full resolve run with the indexes it does not read dropped.

use persistence_kit::Storage;

use crate::database::base::bracket_error::bracket_error;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::schema::BULK_WINDOW_INDEXES;

impl Store {
    /// Run `f` once inside `Storage::with_indices_dropped` over `BULK_WINDOW_INDEXES`, on a writer only (a reader
    /// gets `StoreError::ReadOnly` and `f` never runs). The Kit drops those indexes, runs `f`, and recreates them
    /// from their declarations when `f` ends, so the run's row-by-row writes do not maintain them. Reads inside `f`
    /// answer the same as outside it, by other plans.
    ///
    /// `f`'s value is returned when the window closes cleanly. `f`'s own error is returned unchanged, also when a
    /// recreate failed too: the next `Store::open_writer` recreates a missing index. A Kit failure to drop, or to
    /// recreate after `f` succeeded, returns `StoreError::Kit`. A panic in `f` unwinds through the Kit's window, which
    /// recreates the indexes and lets the panic carry on. After a crash inside the window, the next
    /// `Store::open_writer` recreates them (it applies the schema; a reader open does not).
    ///
    /// It nests with itself and with `Store::with_cold_build` in either order: an index stays dropped until the last
    /// window naming it closes. Call it outside `write_transaction`: the Kit runs each DROP and CREATE as its own
    /// write step, which inside the thread's open transaction runs in it (the DDL commits or rolls back with it, and a
    /// step that fails and makes SQLite roll back ends it). It is meant to wrap the unscoped resolve
    /// step of a cold build, inside `with_cold_build`.
    pub fn with_bulk_index_window<T>(
        &self,
        f: impl FnOnce(&Store) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let mut f = Some(f);
        let mut outcome = None;
        let window = self
            .storage()
            .with_indices_dropped(&BULK_WINDOW_INDEXES, &mut || {
                let Some(f) = f.take() else {
                    return Err(bracket_error("with_bulk_index_window", "the block already ran"));
                };
                if outcome.insert(f(self)).is_err() {
                    return Err(bracket_error("with_bulk_index_window", "the block failed"));
                }
                Ok(())
            });
        match (window, outcome) {
            (_, Some(Err(err))) => Err(err),
            (Ok(()), Some(Ok(value))) => Ok(value),
            (Err(err), _) => Err(StoreError::Kit(err)),
            (Ok(()), None) => Err(StoreError::Kit(bracket_error(
                "with_bulk_index_window",
                "the window did not run the block",
            ))),
        }
    }
}
