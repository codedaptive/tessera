//! A hand-made reader over a few nodes, edges, failed references and files, implementing every part trait of
//! `IndexRead`, so the engine helpers can be tested against a reader that is not a `Store`. Reads the tests do not
//! make panic. Test support past 150 lines: one fake must implement every `IndexRead` part trait, so it cannot be
//! split per symbol.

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
use ::store::reference_tail::reference_name_tail;
use ::store::{SearchTotals, StatsReads, StoreError};

#[derive(Default)]
pub(super) struct LayeredTestReader {
    /// The stored nodes.
    pub(super) nodes: Vec<Node>,
    /// The stored edges.
    pub(super) edges: Vec<Edge>,
    /// The parked references: each a row with status `failed`, its `row_id` its row id.
    pub(super) failed_references: Vec<UnresolvedReference>,
    /// The stored file rows.
    pub(super) files: Vec<FileRecord>,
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
    /// As `Store::failed_references_named`: the tail is the one `park_references` stores as `name_tail`.
    fn failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let mut named: Vec<(String, &UnresolvedReference)> = self
            .failed_references
            .iter()
            .map(|r| {
                let kind = r.reference_kind.as_str();
                (reference_name_tail(&r.reference_name, Some(kind)), r)
            })
            .filter(|(tail, _)| tails.contains(&tail.as_str()))
            .collect();
        named.sort_by(|a, b| (&a.0, a.1.row_id).cmp(&(&b.0, b.1.row_id)));
        Ok(named
            .into_iter()
            .filter_map(|(_, r)| {
                let node = self.nodes.iter().find(|n| n.id == r.from_node_id)?;
                Some((r.clone(), node.clone()))
            })
            .collect())
    }
    /// As `Store::failed_references_from_nodes`, ordered by from-node id, then row id.
    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let mut found: Vec<UnresolvedReference> = self
            .failed_references
            .iter()
            .filter(|r| {
                ids.contains(&r.from_node_id.as_str()) && kinds.contains(&r.reference_kind)
            })
            .cloned()
            .collect();
        found.sort_by(|a, b| (&a.from_node_id, a.row_id).cmp(&(&b.from_node_id, b.row_id)));
        Ok(found)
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
    /// As `Store::parsed_file_counts`: a file is parsed when its `node_count > 1` or a node other than its file node
    /// lies in it.
    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        let mut counts: BTreeMap<&str, (Language, usize, usize)> = BTreeMap::new();
        for file in &self.files {
            let parsed = file.node_count > 1
                || self
                    .nodes
                    .iter()
                    .any(|n| n.file_path == file.path && n.kind != NodeKind::File);
            let entry = counts
                .entry(file.language.as_str())
                .or_insert((file.language, 0, 0));
            entry.1 += 1;
            entry.2 += usize::from(parsed);
        }
        Ok(counts.into_values().collect())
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
