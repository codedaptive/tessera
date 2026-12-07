//! `FailedParseCountAt`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside `database`),
//! so a `LayeredStore` can count its base's failed-parse files at given paths whatever the base is. Code outside the
//! crate cannot name it, as `LayerStamps`.
//! No sibling test: a trait with no behaviour of its own. Its impls' values are proved by
//! `zit_store_failed_parse_count_at` (`overlay/store_failed_parse_count_at_tests.rs`) and
//! `zit_layered_store_failed_parse_count_at` (`overlay/layered_store_failed_parse_count_at_tests.rs`).

use crate::database::base::store_error::StoreError;

/// The per-path part of a layer's `failed_parse_count`, by the same per-file rule, so a layer above can take away
/// what it shadows exactly as the base counted it.
pub trait FailedParseCountAt {
    /// Of the files rows the layer shows at `paths`, how many its `failed_parse_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;
}
