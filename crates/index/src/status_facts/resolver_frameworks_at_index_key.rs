//! `RESOLVER_FRAMEWORKS_AT_INDEX_KEY`: the metadata key of the frameworks the resolver had at the last full index.

/// The store metadata key holding the JSON list of framework names the resolver detected at the last full index (the
/// fork's `resolver_frameworks_at_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:165).
/// A successful `index_repo` writes it (`src/index.ts`:1050).
pub const RESOLVER_FRAMEWORKS_AT_INDEX_KEY: &str = "resolver_frameworks_at_index";
