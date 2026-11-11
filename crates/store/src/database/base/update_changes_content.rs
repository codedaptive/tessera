//! `update_changes_content`: whether an update that changed rows changed index content.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use crate::database::base::is_content_table::is_content_table;
use crate::database::base::is_file_stat_column::is_file_stat_column;

/// Whether setting `values` on rows of `table` is a content change, given that it changed at least one row: on
/// `files` only when it sets a column other than the stat ones (`is_file_stat_column`), elsewhere when `table`
/// is a content table (`is_content_table`).
pub(in crate::database) fn update_changes_content(
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> bool {
    match table {
        "files" => values.keys().any(|column| !is_file_stat_column(column)),
        _ => is_content_table(table),
    }
}
