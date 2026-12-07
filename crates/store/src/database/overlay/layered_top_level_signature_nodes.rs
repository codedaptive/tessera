//! `TopLevelSignatureNodes for LayeredStore`: the top-level signature nodes over a stack.

use ::shared::{Language, Node, NodeKind};

use super::layered_store::LayeredStore;
use super::top_level_signature_nodes::TopLevelSignatureNodes;
use crate::database::base::store_error::StoreError;

/// The pin check (`shadowed_reads`), then the base's nodes whose row the overlay hides
/// (`ShadowedReads::hides_node_row`) dropped, the overlay's added, and the whole sorted by kind text, file path,
/// start line and id (stable, so ties keep base rows first).
impl TopLevelSignatureNodes for LayeredStore {
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let base = self.base.top_level_signature_nodes(kinds, languages, names)?;
        let mut nodes: Vec<Node> = base.into_iter().filter(|node| !shadow.hides_node_row(&node.id)).collect();
        nodes.extend(self.overlay.top_level_signature_nodes(kinds, languages, names)?);
        Ok(by_kind_file_line_id(nodes))
    }
}

/// `nodes` in kind text, file path, start line, id order, byte-wise as SQLite's BINARY collation sorts each layer.
fn by_kind_file_line_id(mut nodes: Vec<Node>) -> Vec<Node> {
    nodes.sort_by(|a, b| {
        (a.kind.as_str(), &a.file_path, a.start_line, &a.id).cmp(&(b.kind.as_str(), &b.file_path, b.start_line, &b.id))
    });
    nodes
}
