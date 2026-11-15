//! `read_index_build_facts`: the index build facts read from a store.

use ::extract_base::EXTRACTION_VERSION;
use ::store::{Store, StoreError};

use super::{assemble_index_build_facts, IndexBuildFacts, INDEX_STATE_KEY};
use crate::git_state::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};

/// The build facts of the index in `store` (`4fdda779`, `src/index.ts`:2184-2215; the fork's MCP `status` reports
/// the stamps and `isIndexStale`, `src/mcp/tools.ts`:9531-9536), against this build's `EXTRACTION_VERSION`: the
/// `index_state`, `indexed_with_version` and `indexed_with_extraction_version` metadata and the store's last-indexed
/// time. It reads no file records and runs no framework detection, so it answers when a stored file record does not
/// decode. Nothing is written; a store error is returned as is.
pub fn read_index_build_facts(store: &Store) -> Result<IndexBuildFacts, StoreError> {
    Ok(assemble_index_build_facts(
        store.metadata(INDEX_STATE_KEY)?.as_deref(),
        store.metadata(INDEXED_WITH_VERSION_KEY)?.as_deref(),
        store.metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY)?.as_deref(),
        store.last_indexed_at()?,
        EXTRACTION_VERSION,
    ))
}
