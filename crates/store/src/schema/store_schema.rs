//! `store_schema`: the store's tables and indexes as a PersistenceKit `SchemaDeclaration`.

use persistence_kit::SchemaDeclaration;

use super::edges_table::edges_table;
use super::files_table::files_table;
use super::nodes_table::nodes_table;
use super::project_metadata_table::project_metadata_table;
use super::store_indices::store_indices;
use super::store_kit_id::STORE_KIT_ID;
use super::store_schema_version::STORE_SCHEMA_VERSION;
use super::unresolved_refs_table::unresolved_refs_table;

/// The declaration the writer passes to `Storage::open`: `nodes`, `edges`, `files`, `unresolved_refs` and
/// `project_metadata` under `STORE_KIT_ID` at `STORE_SCHEMA_VERSION`. Every column is `Int` or `Text`, so a reader
/// that never calls `open` decodes every row exactly (PersistenceKit reads an undeclared INTEGER as `Int` and TEXT
/// as `Text`). There are no migrations yet: version 1 is the format's first.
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
        ],
    )
    .with_indices(store_indices())
}
