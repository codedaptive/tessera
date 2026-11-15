//! `FRAMEWORKS_SINCE_INDEX_KEY`: the metadata key of the frameworks syncs detected since the last full index.

/// The store metadata key holding `{ added, removed }`, the frameworks a sync detected since the last full index
/// (the fork's `frameworks_since_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:157).
/// Nothing in Tessera writes it yet.
pub const FRAMEWORKS_SINCE_INDEX_KEY: &str = "frameworks_since_index";
