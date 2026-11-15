//! `INDEX_STATE_KEY`: the metadata key of how the last full index run ended.

/// The store metadata key holding the last full index run's state (the fork's `index_state`, same name, so the values
/// mean the same: `4fdda779`, `src/index.ts`:2185). `index_repo` writes it: `indexing` before its extraction writes, then
/// `complete`, `partial` or `failed` at the end; a whole-tree sync that succeeds sets an `indexing` it finds to
/// `complete` (`src/index.ts`:713, 920-940, 1866-1868).
pub const INDEX_STATE_KEY: &str = "index_state";
