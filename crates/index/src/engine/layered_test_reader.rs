//! A hand-made reader over a few nodes and edges, implementing every read trait of the store, so the engine helpers
//! can be tested against a reader that is not a `Store`.

use std::collections::BTreeMap;

use ::shared::{
    Edge, EdgeKind, FileRecord, Language, Node, NodeKind, ReferenceKind, UnresolvedReference,
};
use ::store::{
    CatalogNode, CatalogReads, CountReads, DominantFileResult, EdgeReads, FileReads, GraphCounts,
};
use ::store::{
    IndexLayer, LayerId, NameSubstringMatch, NameSubstringOptions, NodeReads, ReferenceReads,
};
use ::store::{SearchTotals, StatsReads, StoreError};

pub(super) struct LayeredTestReader {
    pub(super) nodes: Vec<Node>,
    pub(super) edges: Vec<Edge>,
}

impl NodeReads for LayeredTestReader {
    fn node_by_id(&self, _: &str) -> Result<Option<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        Ok(self
            .nodes
            .iter()
            .filter(|n| ids.contains(&n.id.as_str()))
            .cloned()
            .collect())
    }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> {
        Ok(self
            .nodes
            .iter()
            .filter(|n| n.file_path == path)
            .cloned()
            .collect())
    }
    fn nodes_by_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_name_substring(
        &self,
        _: &str,
        _: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        unimplemented!()
    }
}

impl EdgeReads for LayeredTestReader {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        unimplemented!()
    }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        unimplemented!()
    }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        unimplemented!()
    }
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Ok(self
            .edges
            .iter()
            .filter(|e| {
                ids.contains(&e.target.as_str()) && (kinds.is_empty() || kinds.contains(&e.kind))
            })
            .cloned()
            .collect())
    }
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Ok(self
            .edges
            .iter()
            .filter(|e| kinds.is_empty() || kinds.contains(&e.kind))
            .cloned()
            .collect())
    }
}

impl IndexLayer for LayeredTestReader {
    fn layer_id(&self) -> LayerId {
        unimplemented!()
    }
    fn revision(&self) -> Result<u64, StoreError> {
        unimplemented!()
    }
    fn content_revision(&self) -> Result<u64, StoreError> {
        unimplemented!()
    }
    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        unimplemented!()
    }
}
impl FileReads for LayeredTestReader {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> {
        unimplemented!()
    }
    fn file_by_path(&self, _: &str) -> Result<Option<FileRecord>, StoreError> {
        unimplemented!()
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        unimplemented!()
    }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        unimplemented!()
    }
}
impl ReferenceReads for LayeredTestReader {
    fn references_from(
        &self,
        _: &str,
        _: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        unimplemented!()
    }
    fn pending_references_after(
        &self,
        _: i64,
        _: usize,
        _: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        unimplemented!()
    }
}
impl CountReads for LayeredTestReader {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        unimplemented!()
    }
    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        unimplemented!()
    }
    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        unimplemented!()
    }
    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        unimplemented!()
    }
}
impl CatalogReads for LayeredTestReader {
    fn node_catalog_after(&self, _: i64, _: usize) -> Result<Vec<CatalogNode>, StoreError> {
        unimplemented!()
    }
}
impl StatsReads for LayeredTestReader {
    fn search_totals(&self, _: &[&str]) -> Result<SearchTotals, StoreError> {
        unimplemented!()
    }
    fn term_document_counts(
        &self,
        _: &[&str],
        _: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        unimplemented!()
    }
    fn prefix_document_counts(
        &self,
        _: &[&str],
        _: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        unimplemented!()
    }
}
