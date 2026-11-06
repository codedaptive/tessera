//! `Store::revision`: the change stamp a search sidecar checks against.

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::search::read_revision::read_revision;

impl Store {
    /// A counter that moves on with every committed write transaction: each `write_batch`, `delete_file_rows`,
    /// `park_references` and `delete_references_by_row_id` that commits, whether or not it changed a row. A
    /// rolled-back or failed commit does not move it; `set_metadata` does not either (it changes no node, edge or
    /// reference). 0 on a store no write has committed to. A reader sees each commit's value from its next call.
    ///
    /// Equal values mean no write committed in between; the value itself means nothing else (the first commit
    /// starts it from the clock, see `bump_revision`). One primary-key read.
    pub fn revision(&self) -> Result<u64, StoreError> {
        Ok(read_revision(self.rows().as_ref())?.unwrap_or(0))
    }
}
