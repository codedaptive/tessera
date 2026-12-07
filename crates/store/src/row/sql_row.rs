//! `sql_row`: a row PersistenceKit read, as the `ColumnSource` the `*_from_row` functions take.

use std::collections::BTreeMap;

use persistence_kit::StorageRow;

use super::kit_row::KitRow;
use super::row_error::RowError;
use super::sql_value::SqlValue;

/// `row` with each value as its SQLite storage class. A reader that skips the Kit's `open` gets `Int` for every
/// INTEGER and `Text` for every TEXT column; a writer gets the declared types, `Int` and `Text`, the same. A `Bool`
/// reads as 1 or 0, as the Kit stores it. Any other Kit value (a blob, JSON bytes, a UUID, ...) is
/// `RowError::Unsupported`: no store column holds one, so the file was not written by this store.
pub fn sql_row(row: StorageRow) -> Result<BTreeMap<String, SqlValue>, RowError> {
    Ok(KitRow::from_kit(row)?.into_pairs().into_iter().collect())
}
