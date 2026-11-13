use crate::blast::{Area, AreaTests, BlastReport, BlastStore, Impacted, IncomingEdge, Module};
use std::collections::{BTreeSet, HashMap};
use store::StoreError;
use tool_support::queries_shared::{BlastNode, ChangeStatus, ChangedFile};

pub fn node(id: &str, path: &str, kind: &str, span: &str) -> BlastNode {
    BlastNode {
        id: id.into(),
        name: id.into(),
        path: path.into(),
        kind: kind.into(),
        span: span.into(),
    }
}
pub fn changed(path: &str) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![],
        hunks: vec![],
        ranges_unread: false,
    }
}
pub fn report() -> BlastReport {
    BlastReport {
        basis: "HEAD".into(),
        depth: None,
        changed: vec![],
        unindexed: vec![],
        deleted: vec![],
        seeds: vec![],
        impacted: vec![],
        modules: vec![],
        test_modules: vec![],
        areas: vec![],
        strict: false,
        outside_focus: None,
    }
}
pub fn hit(id: &str, path: &str) -> Impacted {
    Impacted {
        node: node(id, path, "function", "L1-L2"),
        relation: "calls".into(),
        depth: 1,
        questionable: false,
    }
}
pub fn module(label: &str, symbols: Vec<Impacted>) -> Module {
    let mut files: Vec<String> = symbols.iter().map(|s| s.node.path.clone()).collect();
    files.sort();
    files.dedup();
    Module {
        label: label.into(),
        key: label.into(),
        files,
        symbols,
        from: vec![],
    }
}
pub fn area(label: &str, tests: AreaTests) -> Area {
    Area {
        label: label.into(),
        key: format!("{label}/"),
        files: vec![],
        seeds: 0,
        tests,
        test_files: vec![],
        changed_test_files: vec![],
        reached: 0,
        behavioural: 0,
        unreached: vec![],
        seed_names: vec![],
    }
}
#[derive(Default)]
pub struct FakeStore {
    pub nodes: Vec<BlastNode>,
    pub edges: Vec<IncomingEdge>,
    pub incoming: HashMap<String, BTreeSet<String>>,
    pub degrees: HashMap<String, u32>,
}
impl BlastStore for FakeStore {
    fn file_node(&self, path: &str) -> Result<Option<BlastNode>, StoreError> {
        Ok(self
            .nodes
            .iter()
            .find(|n| n.path == path && n.kind == "file")
            .cloned())
    }
    fn symbols_overlapping(
        &self,
        path: &str,
        start: u32,
        end: u32,
    ) -> Result<Vec<BlastNode>, StoreError> {
        let mut nodes: Vec<_> = self
            .nodes
            .iter()
            .filter(|n| n.path == path && n.kind != "file")
            .filter(|n| {
                let bounds: Vec<u32> = n
                    .span
                    .split('-')
                    .filter_map(|s| s.trim_start_matches('L').parse().ok())
                    .collect();
                bounds.len() == 2 && bounds[0] <= end && bounds[1] >= start
            })
            .cloned()
            .collect();
        nodes.sort_by(|a, b| a.span.cmp(&b.span).then(a.id.cmp(&b.id)));
        Ok(nodes)
    }
    fn incoming_edges(
        &self,
        ids: &[String],
        kinds: &[&str],
    ) -> Result<Vec<IncomingEdge>, StoreError> {
        let mut edges: Vec<_> = self
            .edges
            .iter()
            .filter(|e| ids.contains(&e.target) && kinds.contains(&e.kind.as_str()))
            .cloned()
            .collect();
        edges.sort_by(|a, b| (&a.target, &a.kind, &a.source).cmp(&(&b.target, &b.kind, &b.source)));
        Ok(edges)
    }
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, StoreError> {
        Ok(self
            .nodes
            .iter()
            .filter(|n| ids.contains(&n.id))
            .cloned()
            .collect())
    }
    fn incoming_source_paths(
        &self,
        ids: &[String],
    ) -> Result<HashMap<String, BTreeSet<String>>, StoreError> {
        Ok(self
            .incoming
            .iter()
            .filter(|(k, _)| ids.contains(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect())
    }
    fn in_degree(&self, ids: &[String]) -> Result<HashMap<String, u32>, StoreError> {
        Ok(self
            .degrees
            .iter()
            .filter(|(k, _)| ids.contains(k))
            .map(|(k, v)| (k.clone(), *v))
            .collect())
    }
}
