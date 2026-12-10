//! `FailedReferencesBase`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside `database`),
//! so a `LayeredStore` can read its base's failed references by tail or by full name, unpaired, whatever the base is.
//! Code outside the crate cannot name it, as `LayerStamps`.
//! No sibling test: a trait with no behaviour of its own. Its impls' values are proved by
//! `zit_failed_named_pairs_base_reference_with_overlay_only_node` (`overlay/layered_failed_references_named_tests.rs`),
//! `zit_full_name_pairs_base_reference_with_overlay_only_node`
//! (`overlay/layered_failed_references_with_full_name_tests.rs`),
//! `zit_failed_references_pair_base_reference_with_top_overlay_only_node` (`overlay/layered_store_overlay_base_tests.rs`)
//! and the other layered failed-reference read ZITs in those files.

use ::shared::UnresolvedReference;

use crate::database::base::store_error::StoreError;

/// A layer's failed references, as its merged view holds them (layered row ids), before any pairing with a node: the
/// layer above pairs them on its own merged view, where a from-node may exist that this layer lacks.
pub trait FailedReferencesBase {
    /// The failed references whose name tail is one of `tails`, not paired with any node and not filtered by whether
    /// their from-node exists. Order is not part of the contract.
    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    /// The failed references whose `reference_name` is one of `names` (any kind), not paired with any node and not
    /// filtered by whether their from-node exists. Order is not part of the contract.
    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;
}
