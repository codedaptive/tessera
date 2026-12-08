//! `stamp_seed_nonce`: write a fresh seed nonce and the copied-in mark into an index database.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use store::Store;

use super::{nonce_hex, random_bytes::random_bytes, SeedError, SEED_NONCE_KEY};

/// Write a fresh random nonce under `SEED_NONCE_KEY` into the `project_metadata` of the database `db_file` and
/// return it (the fork's `stampSeedNonce`, project-registry.ts:410-441). A seed stamps its staged copy before
/// linking it into place, so no reader sees the database without it; a nonce copied from the source is replaced.
/// In the same open it sets the copied-in mark (`Store::mark_copied_in`, server spec rule 55), so the copy reads as
/// copied in until its catch-up finishes. The TRUNCATE checkpoint moves both rows from the WAL into the main file,
/// the one file a seed links into place. Refuses a missing file, which `Store::open_writer` would create as an empty
/// database.
pub fn stamp_seed_nonce(db_file: &Path) -> Result<String, SeedError> {
    if !db_file.is_file() {
        return Err(SeedError::Io(format!("{} does not exist", db_file.display())));
    }
    let nonce = nonce_hex(&random_bytes::<16>()?);
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
    let store = Store::open_writer(db_file)?;
    store.set_metadata(SEED_NONCE_KEY, &nonce, now_ms)?;
    store.mark_copied_in(now_ms)?;
    // The outcome is not checked: this connection is the only one on the file, so nothing holds the checkpoint off,
    // and closing it (the store drops here) checkpoints again as SQLite's last connection does.
    let _ = store.truncate_wal();
    Ok(nonce)
}
