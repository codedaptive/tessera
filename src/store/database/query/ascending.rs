//! `ascending`: an ORDER BY of several columns, each ascending.

use persistence_kit::{Column, OrderClause};

/// `ORDER BY` each of `columns` of `table`, ascending, in that order.
pub(in crate::store::database) fn ascending(table: &str, columns: &[&str]) -> Vec<OrderClause> {
    columns
        .iter()
        .map(|column| OrderClause::ascending(Column::new(table, *column)))
        .collect()
}
