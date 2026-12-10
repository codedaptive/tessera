//! `segment_vocab_migration`: the step from version 4 to 5, which adds the segment vocabulary table.

use persistence_kit::{Migration, SchemaOperation};

use super::name_segment_vocab_table::name_segment_vocab_table;

/// Version 4 to 5: creates `name_segment_vocab`. It is also a declared table, and the Kit creates declared tables
/// (`CREATE TABLE IF NOT EXISTS`) before it replays migrations, so on a Kit open this create finds the table
/// present. The step names what version 5 adds and records the version. It fills nothing, as the fork's migration 7
/// is DDL only: a migrated index starts with the table empty until node writes or
/// `Store::heal_segment_vocab_if_empty_before` fill it.
pub(super) fn segment_vocab_migration() -> Migration {
    Migration {
        from_version: 4,
        to_version: 5,
        operations: vec![SchemaOperation::CreateTable(name_segment_vocab_table())],
    }
}
