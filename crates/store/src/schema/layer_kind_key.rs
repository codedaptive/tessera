//! `LAYER_KIND_KEY`: the `project_metadata` key that says what a store file is.

/// Its value is `LAYER_KIND_INDEX` for an index or `LAYER_KIND_OVERLAY` for an overlay over one. Nothing writes it
/// yet.
pub const LAYER_KIND_KEY: &str = "layer_kind";
