//! `store_schema`: the store's tables, indexes and migrations as a PersistenceKit `SchemaDeclaration`.

use persistence_kit::SchemaDeclaration;

use super::edge_overrides_table::edge_overrides_table;
use super::edges_table::edges_table;
use super::files_table::files_table;
use super::nodes_table::nodes_table;
use super::overlay_migration::overlay_migration;
use super::path_tombstones_table::path_tombstones_table;
use super::project_metadata_table::project_metadata_table;
use super::reference_overrides_table::reference_overrides_table;
use super::search_counts_migration::search_counts_migration;
use super::search_lengths_table::search_lengths_table;
use super::search_terms_table::search_terms_table;
use super::store_indices::store_indices;
use super::store_kit_id::STORE_KIT_ID;
use super::store_schema_version::STORE_SCHEMA_VERSION;
use super::synthesis_inputs_migration::synthesis_inputs_migration;
use super::unresolved_refs_table::unresolved_refs_table;

/// The declaration the writer passes to `Storage::open`: ten tables, `nodes`, `edges`, `files`, `unresolved_refs`,
/// `project_metadata`, `search_lengths`, `search_terms` and the overlay tables `path_tombstones`, `edge_overrides`
/// and `reference_overrides`, under `STORE_KIT_ID` at `STORE_SCHEMA_VERSION`. Every column is `Int` or `Text`, so a
/// reader that never calls `open` decodes every row exactly (PersistenceKit reads an undeclared INTEGER as `Int` and
/// TEXT as `Text`). Three migrations: version 1 to 2 (`synthesis_inputs_migration`) adds `synthesis_inputs` in SQL:
/// it is not a declared table, because it has a foreign key to `files`, which the Kit cannot declare; version 2 to 3
/// (`search_counts_migration`) flags an index with nodes for the writer open's count backfill (the count tables
/// themselves are declared); version 3 to 4 (`overlay_migration`) names the overlay tables, which are declared too.
pub fn store_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        STORE_KIT_ID,
        STORE_SCHEMA_VERSION,
        vec![
            nodes_table(),
            edges_table(),
            files_table(),
            unresolved_refs_table(),
            project_metadata_table(),
            search_lengths_table(),
            search_terms_table(),
            path_tombstones_table(),
            edge_overrides_table(),
            reference_overrides_table(),
        ],
    )
    .with_indices(store_indices())
    .with_migrations(vec![
        synthesis_inputs_migration(),
        search_counts_migration(),
        overlay_migration(),
    ])
}
