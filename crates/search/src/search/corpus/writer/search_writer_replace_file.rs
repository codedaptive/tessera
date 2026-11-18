//! `SearchWriter::replace_file`.

use super::batch_op::BatchOp;
use super::search_writer::SearchWriter;
use super::unique_nodes::unique_nodes;

impl SearchWriter {
    /// Inside a batch: the file at `path` now holds exactly `nodes`. The call is held, one node per id
    /// (`unique_nodes`), and `commit` replays it (`replay_batch`): the file's earlier live nodes, and any live node
    /// with one of these ids, are retired; each node is posted in the delta tier under `store::node_search_tokens`,
    /// recorded in `search_docs` under `path`, and counted in the live corpus totals. Nothing is written here, so a
    /// failure in that work surfaces at `commit`.
    pub fn replace_file(
        &mut self,
        path: &str,
        nodes: &[::shared::Node],
    ) -> Result<(), String> {
        if self.batch.is_none() {
            return Err("search sidecar: replace_file outside begin/commit".to_string());
        }
        let nodes = unique_nodes(nodes).into_iter().cloned().collect();
        self.pending.push(BatchOp::Replace {
            path: path.to_string(),
            nodes,
        });
        Ok(())
    }
}
