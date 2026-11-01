//! `SEARCH_KIT_ID`: the name PersistenceKit records the sidecar's schema version under.

/// The kit id of the sidecar's `SchemaDeclaration` (`search_schema`), distinct from the store's `tessera.store`, so
/// the sidecar's version never mixes with the index's.
pub(super) const SEARCH_KIT_ID: &str = "tessera-search";
