//! `BASE_CONTENT_REVISION_KEY`: the `project_metadata` key for the base revision an overlay is pinned to.

/// Its value is the base index's content revision the overlay was built against, in decimal.
/// `LayeredStore::create` and `LayeredStore::write_batch_pinned` (or any
/// `write_batch_with_metadata` that carries it, as sync's overlay build does) write it; `MetadataWrites::set_metadata`
/// on a `LayeredStore` refuses it. `LayeredStore::clear_overlay` and `clear_overlay_removing` remove it, and so does
/// `reference_copy_ordinal_migration` on an overlay it clears.
pub const BASE_CONTENT_REVISION_KEY: &str = "base_content_revision";
