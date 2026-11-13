//! `LAYER_KIND_INDEX`: the `LAYER_KIND_KEY` value for an index.

/// Marks a store file as an index: a base layer, which holds its own rows and nothing hidden. Nothing writes it yet.
pub const LAYER_KIND_INDEX: &str = "index";
