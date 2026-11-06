//! `bump_revision`: move the revision counter on, inside the caller's write transaction.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use persistence_kit::{RowStore, TypedValue};

use crate::store::database::base::store_error::StoreError;
use crate::store::database::search::read_revision::read_revision;
use crate::store::database::search::revision_key::REVISION_KEY;

/// Set the counter to one more than it is, or, on a store with none yet, to the clock in microseconds since the
/// epoch; returns the new value. One read and one upsert of a `project_metadata` row (the Kit's upsert adds a
/// pre-read of the same row).
///
/// Why the clock and not 1: a discarded index rebuilt from nothing would otherwise count 1, 2, ... again and could
/// reach a value a search sidecar recorded for the old index. Each write transaction takes well over a
/// microsecond, so a rebuild starts above every value the old index reached, unless the clock went back.
///
/// Called by `Store::write_transaction` after the work succeeded and before `COMMIT`: a rolled-back or failed
/// commit takes the new value with it.
pub(in crate::store::database) fn bump_revision(rows: &dyn RowStore) -> Result<u64, StoreError> {
    let now = now_micros();
    let next = match read_revision(rows)? {
        Some(current) => current.saturating_add(1),
        None => now.max(1),
    };
    let values = BTreeMap::from([
        (
            "key".to_string(),
            TypedValue::Text(REVISION_KEY.to_string()),
        ),
        ("value".to_string(), TypedValue::Text(next.to_string())),
        (
            "updated_at".to_string(),
            TypedValue::Int(i64::try_from(now / 1_000).unwrap_or(i64::MAX)),
        ),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()])
        .map_err(StoreError::Kit)?;
    Ok(next)
}

/// Microseconds since the epoch; 0 for a clock set before it.
fn now_micros() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}
