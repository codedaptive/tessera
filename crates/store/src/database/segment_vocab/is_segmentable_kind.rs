//! `is_segmentable_kind`: which node kinds give their name to the segment vocabulary.

use ::shared::NodeKind;

/// False for `file` and `import`, true for every other kind (the fork's `isSegmentableKind`, queries.ts:843). A
/// file's basename repeats the symbols inside it, and an import is named after a module specifier, not a symbol, so
/// their rows would only skew the vocabulary. The one gate: the node write (`insert_nodes`) and the overlay write
/// handle's merged name pages (`merged_segmentable_name_pages`) ask it directly, and the plain heal's pages and the
/// plain prune filter nodes by `segmentable_kind_filter`, which is built from it.
pub(in crate::database) fn is_segmentable_kind(kind: NodeKind) -> bool {
    !matches!(kind, NodeKind::File | NodeKind::Import)
}
