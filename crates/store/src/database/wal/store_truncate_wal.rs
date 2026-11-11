//! `Store::truncate_wal`: a writer-only TRUNCATE checkpoint through the existing Kit maintenance path.

use crate::database::base::store::Store;

use super::truncate_outcome::TruncateOutcome;

impl Store {
    /// Run the Kit's TRUNCATE checkpoint on a writer, stopping before VACUUM.
    ///
    /// `Checkpointed` means the checkpoint ran; it may have been busy, so it does not mean the WAL is empty.
    /// `Refused` means the result did not establish that the checkpoint ran. A reader runs no Kit maintenance;
    /// an open write transaction, insufficient disk capacity or another Kit refusal prevents the checkpoint.
    /// An unexpected successful maintenance result is also classified as `Refused`.
    ///
    /// For a writer, takes the store's connection lock, so it never overlaps the connection swap inside
    /// `Store::reconnect`. It may run just before the swap on the old connection, or just after it on the new
    /// one before that connection's Kit `open`; both are safe. It does not serialise with row-handle work
    /// (that is how an open transaction makes it `Refused`). Overlapping the writer's heal thread
    /// (own connection) is safe.
    pub fn truncate_wal(&self) -> TruncateOutcome {
        if self.require_writer().is_err() {
            return TruncateOutcome::Refused;
        }
        let connection = self.lock_connection();
        super::truncate_wal::truncate_wal(&connection.storage)
    }
}
