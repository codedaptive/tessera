//! `overlay_migration`: the step from version 3 to 4, which adds the overlay tables.

use persistence_kit::{Migration, SchemaOperation};

use super::edge_overrides_table::edge_overrides_table;
use super::path_tombstones_table::path_tombstones_table;
use super::reference_overrides_table::reference_overrides_table;

/// Version 3 to 4: creates `path_tombstones`, `edge_overrides` and `reference_overrides`. The three are also
/// declared tables, and the Kit creates declared tables (`CREATE TABLE IF NOT EXISTS`) before it replays
/// migrations, so on a Kit open these creates find the tables present. The step names what version 4 adds and
/// records the version; existing rows are untouched.
pub(super) fn overlay_migration() -> Migration {
    Migration {
        from_version: 3,
        to_version: 4,
        operations: vec![
            SchemaOperation::CreateTable(path_tombstones_table()),
            SchemaOperation::CreateTable(edge_overrides_table()),
            SchemaOperation::CreateTable(reference_overrides_table()),
        ],
    }
}
