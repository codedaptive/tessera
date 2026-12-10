//! `FailedReferencesWithFullNameBase`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside
//! `database`), so a `LayeredStore` can read its base's failed references with some full names whatever the base is.
//! Code outside the crate cannot name it, as `LayerStamps`.
//! No sibling test: a trait with no behaviour of its own. Its impls' values are proved by
//! `zit_full_name_handle_reads_merged_failed_references` (`overlay/layered_failed_references_with_full_name_tests.rs`).

use ::shared::{Node, UnresolvedReference};

use crate::database::base::store_error::StoreError;

/// A layer's failed references with some full names, each with its from-node, as the layer's merged view answers
/// `Store::failed_references_with_full_name`.
pub trait FailedReferencesWithFullNameBase {
    /// The failed references whose `reference_name` is one of `names` (any kind), each paired with its from-node; a
    /// reference whose from-node the layer lacks is left out. Ordered by reference name, then row id.
    fn failed_references_with_full_name(&self, names: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError>;
}
