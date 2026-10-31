//! Rows: the mapping between the `crate::shared` types and the column values of CodeGraph's tables, with the
//! fork's conventions (`src/db/queries.ts`). A boolean is stored as 1 or 0 and read back as "is 1". An absent
//! optional is NULL. A list or object is stored as compact JSON text and read back as `None` when the text is empty
//! or does not parse to the field's shape. No SQLite here: a store binds the values these functions give and passes
//! the rows it reads in through `ColumnSource`.

mod column_source;
mod edge_from_row;
mod edge_to_columns;
mod file_record_from_row;
mod file_record_to_columns;
mod node_from_row;
mod node_to_columns;
mod read;
mod row_error;
mod sql_value;
mod unresolved_reference_from_row;
mod unresolved_reference_to_columns;
mod write;

pub use column_source::ColumnSource;
pub use edge_from_row::edge_from_row;
pub use edge_to_columns::edge_to_columns;
pub use file_record_from_row::file_record_from_row;
pub use file_record_to_columns::file_record_to_columns;
pub use node_from_row::node_from_row;
pub use node_to_columns::node_to_columns;
pub use row_error::RowError;
pub use sql_value::SqlValue;
pub use unresolved_reference_from_row::unresolved_reference_from_row;
pub use unresolved_reference_to_columns::unresolved_reference_to_columns;

#[cfg(test)]
mod column_source_tests;
#[cfg(test)]
mod edge_from_row_tests;
#[cfg(test)]
mod edge_to_columns_tests;
#[cfg(test)]
mod file_record_from_row_tests;
#[cfg(test)]
mod file_record_to_columns_tests;
#[cfg(test)]
mod node_from_row_tests;
#[cfg(test)]
mod node_to_columns_tests;
#[cfg(test)]
mod row_error_tests;
#[cfg(test)]
mod sql_value_tests;
#[cfg(test)]
mod unresolved_reference_from_row_tests;
#[cfg(test)]
mod unresolved_reference_to_columns_tests;
