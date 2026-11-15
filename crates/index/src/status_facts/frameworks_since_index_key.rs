//! `FRAMEWORKS_SINCE_INDEX_KEY`: the metadata key of the frameworks syncs detected since the last full index.

/// The store metadata key holding `{ added, removed }`, the frameworks a sync detected since the last full index
/// (the fork's `frameworks_since_index`, same name, so the values mean the same: `4fdda779`, `src/index.ts`:157).
/// A successful `index_repo` clears it to "", and a sync that detects frameworks records the change against
/// `frameworks_at_index` (`src/index.ts`:1049, 1065-1078).
pub const FRAMEWORKS_SINCE_INDEX_KEY: &str = "frameworks_since_index";
