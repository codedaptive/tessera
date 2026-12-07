//! `LAYER_SCOPE_DIGEST_KEY`: the overlay's metadata key of the scope digest its build saw.
//!
//! Proven by the ZITs `zit_scope_layer_edit_rebuilds_the_merged_view` and `zit_scope_layer_empty_digest_rebuilds_once`
//! (crates/tessera/tests/sync/layer_scope_catch_up.rs).

/// The overlay store's metadata key holding the scope digest (`scope_digest` of its folder, server spec rule 11, Scope
/// files) that its last finished build read: `build_overlay` empties it in the write that marks the build under way,
/// and `sync_overlay` records it with the layer's commit in the build's last write. `catch_up_overlay` rebuilds a
/// current layer whose value is absent, empty or not its folder's digest now.
///
/// It is not `SCOPE_DIGEST_KEY` because the handle's metadata read is merged (the overlay's value, else the base's)
/// and the store has no read of one layer alone: a layer that recorded no digest of its own would read the base's.
/// Over a full-index base, which never writes this key, a layer that recorded none reads `None`; over a stacked layer
/// the base layer's value shows through the merged read.
pub const LAYER_SCOPE_DIGEST_KEY: &str = "layer_scope_digest";
