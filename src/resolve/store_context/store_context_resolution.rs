//! `ResolutionContext` for `StoreContext`.

use super::list_subdirectories::list_subdirectories;
use super::StoreContext;
use crate::resolve::context::ResolutionContext;
use crate::shared::{EdgeKind, Node, ReferenceKind};

/// The edges a supertype walk follows (the fork's `RESOLUTION_READ_EDGE_KINDS`).
const SUPERTYPE_KINDS: [EdgeKind; 2] = [EdgeKind::Extends, EdgeKind::Implements];

/// The references that name a supertype.
const SUPERTYPE_REFERENCES: [ReferenceKind; 2] = [
    ReferenceKind::Edge(EdgeKind::Extends),
    ReferenceKind::Edge(EdgeKind::Implements),
];

impl ResolutionContext for StoreContext<'_> {
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node> {
        self.keep(self.store.nodes_by_file(file_path))
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.keep(self.store.nodes_by_name(name))
    }

    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node> {
        self.keep(self.store.nodes_by_qualified_name(qualified_name))
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.keep(self.store.node_by_id(id))
    }

    fn get_all_files(&self) -> Vec<String> {
        let files = self.keep(self.store.all_files());
        files.into_iter().map(|f| f.path).collect()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.keep(self.store.file_by_path(path)).is_some()
    }

    fn read_file(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.disk_path(path)).ok()
    }

    fn file_exists(&self, path: &str) -> bool {
        self.disk_path(path).is_file()
    }

    fn is_directory(&self, path: &str) -> bool {
        self.disk_path(path).is_dir()
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        list_subdirectories(&self.disk_path(path))
    }

    /// The targets of the stored `extends`/`implements` edges, in the store's edge order (kind, target, line,
    /// column, as the fork's `getOutgoingEdges`); a target the store does not hold is left out.
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        let edges = self.keep(self.store.edges_out(node_id, &SUPERTYPE_KINDS));
        edges
            .iter()
            .filter_map(|e| self.keep(self.store.node_by_id(&e.target)))
            .collect()
    }

    /// The names of the node's stored `extends`/`implements` references, sorted, each once (the fork's
    /// `getUnresolvedReferenceSourcesNamed`, a `SELECT DISTINCT` with no status filter). They are the unresolved
    /// ones because the store driver deletes a reference's row once it resolves; a prerequisite a running pass has
    /// not tried yet is listed too, as in the fork.
    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        let rows = self.keep(self.store.references_from(node_id, &SUPERTYPE_REFERENCES));
        let mut names: Vec<String> = rows.into_iter().map(|r| r.reference_name).collect();
        names.sort();
        names.dedup();
        names
    }
}
