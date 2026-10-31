//! `MIGRATIONS`: every migration, in version order.

use super::migration::Migration;
use super::migration_versions::{
    V10, V11, V12, V13, V14, V15, V16, V2, V3, V4, V5, V6, V7, V8, V9,
};

/// Every migration in ascending version order, from 2 to `SCHEMA_VERSION`. Version 1 is the initial schema and
/// has no migration. A new database gets the current schema straight from `SCHEMA_SQL`.
pub const MIGRATIONS: &[Migration] = &[
    V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14, V15, V16,
];
