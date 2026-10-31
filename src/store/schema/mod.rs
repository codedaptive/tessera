//! The CodeGraph schema as data: its text, its version, the migrations from older versions and the rule for which
//! run, and the `schema_versions` bookkeeping SQL (the fork's `src/db/schema.sql` and `src/db/migrations.ts`).

mod migration;
mod migration_step;
mod migration_versions;
mod migrations;
mod pending_migrations;
mod schema_sql;
mod schema_version;
mod schema_versions_sql;
mod tail_rewrite;
mod tail_rewrite_new_tail;

pub use migration::Migration;
pub use migration_step::MigrationStep;
pub use migrations::MIGRATIONS;
pub use pending_migrations::pending_migrations;
pub use schema_sql::SCHEMA_SQL;
pub use schema_version::SCHEMA_VERSION;
pub use schema_versions_sql::SchemaVersionsSql;
pub use tail_rewrite::TailRewrite;

#[cfg(test)]
mod migration_step_tests;
#[cfg(test)]
mod migration_tests;
#[cfg(test)]
mod migrations_tests;
#[cfg(test)]
mod pending_migrations_tests;
#[cfg(test)]
mod schema_sql_tests;
#[cfg(test)]
mod schema_version_tests;
#[cfg(test)]
mod schema_versions_sql_tests;
#[cfg(test)]
mod tail_rewrite_new_tail_tests;
#[cfg(test)]
mod tail_rewrite_tests;
