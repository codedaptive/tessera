//! `SearchWriter::rebuild`.

use super::search_writer::SearchWriter;
use super::unique_nodes::unique_nodes;
use super::write_base_tables::write_base_tables;
use crate::shared::Node;
use crate::store::location::remove_database_files;
use crate::tools::search::corpus::base_path::base_path;
use crate::tools::search::corpus::build_base::build_base;
use crate::tools::search::corpus::node_search_tokens::node_search_tokens;
use crate::tools::search::corpus::read_search_meta::read_search_meta;
use crate::tools::search::corpus::remove_base_files::remove_base_files;

impl SearchWriter {
    /// Replace the whole corpus with `nodes`, every node the store holds (after a full index). In order: a new base
    /// tier file for the next generation (`build_base`, shard merged into a Kit store); the sidecar's document rows
    /// and live corpus totals pointed at it in one transaction
    /// (`write_base_tables`), which is the moment readers switch; the delta tier emptied; older base files deleted.
    /// A crash between two steps leaves a sidecar readers still read correctly: until the tables switch they use the
    /// old base, and after it they drop delta postings no live row names. A batch left open is rolled back first.
    pub fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.abort_batch();
        let sidecar = self.sidecar.clone();
        let handles = self.handles()?;
        let old = read_search_meta(handles.rows.as_ref())?.unwrap_or_default();
        let generation = old.base_generation + 1;
        let docs: Vec<(&str, &str, Vec<String>)> = unique_nodes(nodes)
            .into_iter()
            .map(|node| {
                (
                    node.id.as_str(),
                    node.file_path.as_str(),
                    node_search_tokens(node),
                )
            })
            .collect();
        let base = base_path(&sidecar, generation);
        build_base(&base, &docs)?;
        if let Err(err) = write_base_tables(handles.rows.as_ref(), &docs, generation, old) {
            // Closing the connections ends a transaction a failed commit may have left open.
            self.handles = None;
            let _ = remove_database_files(&base);
            return Err(err);
        }
        handles
            .delta
            .clear_all()
            .map_err(|err| format!("search sidecar: emptying the delta tier: {err}"))?;
        remove_base_files(&sidecar, Some(generation));
        Ok(())
    }
}
