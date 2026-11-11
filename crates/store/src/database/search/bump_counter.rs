//! `bump_counter`: move a `project_metadata` counter on, inside the caller's write transaction.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::search::read_counter::read_counter;

/// Set the counter under `key` to one more than it is, or, when it has never been written, to the clock in
/// microseconds since the epoch (at least 1); returns the new value. One read (`read_counter`, so an unreadable
/// value fails and is left as it is) and one upsert of a `project_metadata` row (the Kit's upsert adds a pre-read
/// of the same row).
///
/// Why the clock and not 1: a discarded index rebuilt from nothing would otherwise count 1, 2, ... again and could
/// reach a value a search sidecar recorded for the old index. Each write transaction takes well over a
/// microsecond, so a rebuild starts above every value the old index reached, unless the clock went back.
pub(in crate::database) fn bump_counter(rows: &dyn RowStore, key: &str) -> Result<u64, StoreError> {
    let now = now_micros();
    let next = match read_counter(rows, key)? {
        Some(current) => current.saturating_add(1),
        None => now.max(1),
    };
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(key.to_string())),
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
