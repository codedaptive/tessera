//! `OVERLAY_TABLES`: every table an overlay holds rows of.

/// Every table an overlay holds rows of, in the order a full clear deletes them: `synthesis_inputs` goes before
/// `files`, whose delete would cascade to it. `LayeredStore::clear_overlay` and `clear_overlay_removing` empty them
/// for a rebuild, and `reference_copy_ordinal_migration` empties them on an overlay that holds a reference override.
pub(crate) const OVERLAY_TABLES: [&str; 11] = [
    "synthesis_inputs",
    "path_tombstones",
    "edge_overrides",
    "reference_overrides",
    "name_segment_vocab",
    "unresolved_refs",
    "edges",
    "search_terms",
    "search_lengths",
    "nodes",
    "files",
];
