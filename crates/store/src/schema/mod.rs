//! The store's format: its tables, indexes and migrations as a PersistenceKit `SchemaDeclaration`, the kit id its
//! version is recorded under, and that version.

mod edges_table;
mod files_table;
mod nodes_table;
mod project_metadata_table;
mod search_counts_migration;
mod search_lengths_table;
mod search_terms_table;
mod store_indices;
mod store_kit_id;
pub mod store_schema;
mod store_schema_version;
mod synthesis_inputs_migration;
mod unresolved_refs_table;
pub use store_kit_id::STORE_KIT_ID;
pub use store_schema::store_schema;
pub use store_schema_version::STORE_SCHEMA_VERSION;
#[cfg(test)]
mod search_counts_migration_tests;
#[cfg(test)]
mod store_schema_tests;
#[cfg(test)]
mod synthesis_inputs_migration_tests;
