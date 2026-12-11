//! `FailedParseCountAt`: a sealed supertrait of `OverlayBase` (public, in a module visible only inside `database`),
//! so a `LayeredStore` can count its base's failed-parse, no-extractor and fallback-only files, and the last two's
//! by-extension maps, at given paths whatever the base is. Code outside the crate cannot name it, as `LayerStamps`.
//! No sibling test: a trait with no behaviour of its own. Its impls' values are proved by
//! `zit_store_failed_parse_count_at`, `zit_store_no_extractor_count_at`, `zit_store_fallback_only_count_at`,
//! `zit_store_no_extractor_counts_by_extension_at` and `zit_store_fallback_only_counts_by_extension_at`
//! (`overlay/store_failed_parse_count_at_tests.rs`), and `zit_layered_store_failed_parse_count_at`,
//! `zit_layered_store_no_extractor_count_at`, `zit_layered_store_fallback_only_count_at`,
//! `zit_layered_no_extractor_counts_by_extension_at` and `zit_layered_fallback_only_counts_by_extension_at`
//! (`overlay/layered_store_failed_parse_count_at_tests.rs`).

use std::collections::BTreeMap;

use crate::database::base::store_error::StoreError;

/// The per-path parts of a layer's `failed_parse_count`, `no_extractor_count`, `fallback_only_count` and the last
/// two's by-extension maps, each by the same per-file rule as its whole, so a layer above can take away what it
/// shadows exactly as the base counted it. `FileReads::size_exceeded_paths` has no `_at` part: it lists paths, so the
/// layer above filters the base's by `ShadowedReads::hides_path`.
pub trait FailedParseCountAt {
    /// Of the files rows the layer shows at `paths`, how many its `failed_parse_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;

    /// Of the files rows the layer shows at `paths`, how many its `no_extractor_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;

    /// Of the files rows the layer shows at `paths`, how many its `fallback_only_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;

    /// Of the files rows the layer shows at `paths`, those its `no_extractor_counts_by_extension` counts, by
    /// extension. Repeated paths count once; a path with no row counts nothing.
    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError>;

    /// Of the files rows the layer shows at `paths`, those its `fallback_only_counts_by_extension` counts, by
    /// extension. Repeated paths count once; a path with no row counts nothing.
    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError>;
}
