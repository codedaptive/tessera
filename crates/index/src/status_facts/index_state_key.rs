//! `INDEX_STATE_KEY`: the metadata key of how the last full index run ended.

/// The store metadata key holding the last full index run's state (the fork's `index_state`, same name, so the values
/// mean the same: `4fdda779`, `src/index.ts`:2185). Nothing in Tessera writes it yet.
pub const INDEX_STATE_KEY: &str = "index_state";
