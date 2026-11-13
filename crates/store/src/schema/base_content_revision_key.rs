//! `BASE_CONTENT_REVISION_KEY`: the `project_metadata` key for the base revision an overlay is pinned to.

/// Its value is the base index's content revision the overlay was built against (design D4). Nothing writes it
/// yet.
pub const BASE_CONTENT_REVISION_KEY: &str = "base_content_revision";
