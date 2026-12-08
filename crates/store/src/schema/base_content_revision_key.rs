//! `BASE_CONTENT_REVISION_KEY`: the `project_metadata` key for the base revision an overlay is pinned to.

/// Its value is the base index's content revision the overlay was built against (design D4), in decimal.
/// `LayeredStore::create`, `LayeredStore::pin_base` and `LayeredStore::write_batch_pinned` (or any
/// `write_batch_with_metadata` that carries it, as sync's overlay build does) write it; `MetadataWrites::set_metadata`
/// on a `LayeredStore` refuses it. `LayeredStore::clear_overlay` removes it, and so does
/// `reference_copy_ordinal_migration` on an overlay it clears.
pub const BASE_CONTENT_REVISION_KEY: &str = "base_content_revision";
