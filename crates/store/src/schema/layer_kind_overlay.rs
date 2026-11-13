//! `LAYER_KIND_OVERLAY`: the `LAYER_KIND_KEY` value for an overlay.

/// Marks a store file as an overlay: a layer whose rows, tombstones and overrides apply over a base index. Nothing
/// writes it yet.
pub const LAYER_KIND_OVERLAY: &str = "overlay";
