//! `IndexRead`: the whole read API, one bound for readers.

use super::catalog_reads::CatalogReads;
use super::count_reads::CountReads;
use super::edge_reads::EdgeReads;
use super::file_reads::FileReads;
use super::index_layer::IndexLayer;
use super::node_reads::NodeReads;
use super::reference_reads::ReferenceReads;
use super::stats_reads::StatsReads;

/// Every read a reader of the index makes, as one bound (`&dyn IndexRead` or `impl IndexRead`). Anything that
/// implements all its parts implements it; `Store` does, as a single layer, and `LayeredStore` does, as a stack of an
/// overlay over its base. `StatsReads` is the BM25 counts (S-90).
pub trait IndexRead:
    IndexLayer + NodeReads + EdgeReads + FileReads + ReferenceReads + CountReads + CatalogReads + StatsReads
{
}

impl<
        T: IndexLayer
            + NodeReads
            + EdgeReads
            + FileReads
            + ReferenceReads
            + CountReads
            + CatalogReads
            + StatsReads
            + ?Sized,
    > IndexRead for T
{
}
