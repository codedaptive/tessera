//! `MemoBounds::default`: the fork's cache sizes.

use super::MemoBounds;

/// The fork's `DEFAULT_CACHE_LIMIT` (`src/resolution/index.ts`): the per-key caches' size.
const LIMIT: usize = 5_000;

impl Default for MemoBounds {
    /// The fork's `ReferenceResolver` cache sizes: 5,000 per key cache; the file text a fifth of that (at least 64),
    /// being heavier; ids four times that (at least 20,000), since every resolved reference re-reads its target a
    /// few times; the supertype memos 50,000, the size at which the fork clears its own. The fork clears its
    /// existence-probe memo at 200,000 entries (`src/resolution/index.ts`:1046); here it is a key cache like the
    /// others.
    fn default() -> Self {
        MemoBounds {
            nodes_by_name: LIMIT,
            nodes_in_file: LIMIT,
            nodes_by_qualified_name: LIMIT,
            node_by_id: (LIMIT * 4).max(20_000),
            file_text: (LIMIT / 5).max(64),
            disk_probes: LIMIT,
            supertypes: 50_000,
            all_files: true,
        }
    }
}
