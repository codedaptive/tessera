//! `LAYER_KIND_KEY`: the `project_metadata` key that says what a store file is.

/// Its value is `LAYER_KIND_INDEX` for an index or `LAYER_KIND_OVERLAY` for an overlay over one. `LayeredStore::create`
/// writes `LAYER_KIND_OVERLAY`; nothing writes `LAYER_KIND_INDEX`, so an index is a file without the key or with that
/// value.
pub const LAYER_KIND_KEY: &str = "layer_kind";
