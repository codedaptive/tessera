//! `ColumnSource`: a row read from a table, looked up by column name.

use super::sql_value::SqlValue;

/// A row, by column name. The `*_from_row` functions look columns up by name, not position, because the column
/// order differs between a database created from the schema text and one migrated to it: `nodes.return_type` is
/// added last by migration 5 but sits before `updated_at` in the schema text.
pub trait ColumnSource {
    /// The value of `name`, or `None` when the row has no such column.
    fn column(&self, name: &str) -> Option<&SqlValue>;
}

/// The `(column, value)` pairs the `*_to_columns` functions return, or any row a store builds the same way.
impl<'a> ColumnSource for [(&'a str, SqlValue)] {
    fn column(&self, name: &str) -> Option<&SqlValue> {
        self.iter()
            .find(|(column, _)| *column == name)
            .map(|(_, value)| value)
    }
}
