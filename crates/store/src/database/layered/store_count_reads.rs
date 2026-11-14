//! `CountReads for Store`: the row counts on a single layer.

use ::shared::{EdgeKind, Language, NodeKind};

use super::count_reads::CountReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;

/// Each method calls the inherent method of the same name.
impl CountReads for Store {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        Store::counts(self)
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        Store::node_kind_counts(self)
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        Store::edge_kind_counts(self)
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        Store::file_language_counts(self)
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        Store::parsed_file_counts(self)
    }
}
