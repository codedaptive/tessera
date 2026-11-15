//! `FRAMEWORKS_AT_INDEX_KEY`: the metadata key of the frameworks the last full index extracted every file with.

/// The store metadata key holding the JSON list of framework names, sorted, that the last full index extracted every
/// file with (the fork's `frameworks_at_index`, same name, so the values mean the same: `4fdda779`,
/// `src/index.ts`:151-152). A sync compares the frameworks it detects against it.
pub(crate) const FRAMEWORKS_AT_INDEX_KEY: &str = "frameworks_at_index";
