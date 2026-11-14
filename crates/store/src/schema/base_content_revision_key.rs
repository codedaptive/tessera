//! `BASE_CONTENT_REVISION_KEY`: the `project_metadata` key for the base revision an overlay is pinned to.

/// Its value is the base index's content revision the overlay was built against (design D4), in decimal.
/// `LayeredStore::create` and `LayeredStore::pin_base` write it; `LayeredStore::clear_overlay` removes it.
pub const BASE_CONTENT_REVISION_KEY: &str = "base_content_revision";
