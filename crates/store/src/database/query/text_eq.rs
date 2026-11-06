//! `text_eq`: a column equal to a text value.

use persistence_kit::{Column, StoragePredicate, TypedValue};

/// `table.column = value`.
pub(in crate::store::database) fn text_eq(
    table: &str,
    column: &str,
    value: &str,
) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new(table, column),
        TypedValue::Text(value.to_string()),
    )
}
