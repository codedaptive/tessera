//! `STORE_KIT_ID`: the name PersistenceKit records the store's schema version under.

/// The kit id of the store's `SchemaDeclaration`. PersistenceKit keeps one version per kit id in
/// `_storagekit_migrations`, so this name is how a reader finds the version of the file it opened.
pub const STORE_KIT_ID: &str = "tessera.store";
