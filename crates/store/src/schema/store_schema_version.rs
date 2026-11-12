//! `STORE_SCHEMA_VERSION`: the version of the store's own format.

/// The version of the tables `store_schema` declares. A change to them raises this and adds a PersistenceKit
/// `Migration` to the declaration; the Kit replays pending migrations on the writer's `open`. Version 2 adds
/// `synthesis_inputs` (`synthesis_inputs_migration`); version 3 adds the BM25 count tables `search_lengths` and
/// `search_terms` (`search_counts_migration`).
pub const STORE_SCHEMA_VERSION: i32 = 3;
