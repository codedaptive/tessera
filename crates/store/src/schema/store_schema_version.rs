//! `STORE_SCHEMA_VERSION`: the version of the store's own format.

/// The version of the tables `store_schema` declares. A change to them raises this and adds a PersistenceKit
/// `Migration` to the declaration; the Kit replays pending migrations on the writer's `open`.
pub const STORE_SCHEMA_VERSION: i32 = 1;
