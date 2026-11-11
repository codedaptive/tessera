//! `IndexRead`: the whole read API, one bound for readers.

use super::catalog_reads::CatalogReads;
use super::count_reads::CountReads;
use super::edge_reads::EdgeReads;
use super::file_reads::FileReads;
use super::index_layer::IndexLayer;
use super::node_reads::NodeReads;
use super::reference_reads::ReferenceReads;

/// Every read a reader of the index makes, as one bound (`&dyn IndexRead` or `impl IndexRead`). Anything that
/// implements all its parts implements it; `Store` does, as a single layer. A later stats part (the BM25 counts,
/// S-90) joins the supertrait list.
pub trait IndexRead: IndexLayer + NodeReads + EdgeReads + FileReads + ReferenceReads + CountReads + CatalogReads {}

impl<T: IndexLayer + NodeReads + EdgeReads + FileReads + ReferenceReads + CountReads + CatalogReads + ?Sized> IndexRead
    for T
{
}
