//! `SearchWriter::replace_file`.

use std::collections::BTreeSet;

use super::retire_docs::retire_docs;
use super::search_writer::SearchWriter;
use super::unique_nodes::unique_nodes;
use crate::tools::search::corpus::add_terms::add_terms;
use crate::tools::search::corpus::doc_row::doc_row;
use crate::tools::search::corpus::doc_tier::DocTier;
use crate::tools::search::corpus::node_search_tokens::node_search_tokens;

impl SearchWriter {
    /// Inside a batch: the file at `path` now holds exactly `nodes`. Its earlier live nodes, and any live node with
    /// one of these ids, are retired; each node is posted in the delta tier under `node_search_tokens`, recorded in
    /// `search_docs` under `path`, and counted in the totals; new tokens join `search_terms`. An error rolls the
    /// whole batch back.
    pub fn replace_file(
        &mut self,
        path: &str,
        nodes: &[crate::shared::Node],
    ) -> Result<(), String> {
        let (Some(handles), Some(meta)) = (self.handles.as_ref(), self.batch.as_mut()) else {
            return Err("search sidecar: replace_file outside begin/commit".to_string());
        };
        let nodes = unique_nodes(nodes);
        let ids: Vec<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
        let result = (|| {
            retire_docs(handles, meta, path, &ids)?;
            let mut terms = BTreeSet::new();
            for node in nodes {
                let tokens = node_search_tokens(node);
                let length = tokens.len() as i64;
                handles
                    .delta
                    .index(&node.id, &tokens, "")
                    .map_err(|err| format!("search sidecar: posting {}: {err}", node.id))?;
                let row = doc_row(&node.id, path, length, DocTier::Delta);
                handles
                    .rows
                    .upsert("search_docs", row, &["node_id".to_string()])
                    .map_err(|err| format!("search sidecar: recording {}: {err}", node.id))?;
                meta.documents += 1;
                meta.total_tokens += length;
                terms.extend(tokens);
            }
            add_terms(handles.rows.as_ref(), &terms)
        })();
        if result.is_err() {
            self.abort_batch();
        }
        result
    }
}
