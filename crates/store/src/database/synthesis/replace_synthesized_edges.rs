//! `Store::replace_synthesized_edges`: swap the whole synthesized edge set and the files it was read from.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, StoragePredicate, TypedValue};

use ::shared::Edge;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::synthesis::synthesis_replace_report::SynthesisReplaceReport;
use crate::database::synthesis::synthesized_edges::synthesized_edges;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::delete_edge_rows::delete_edge_rows;
use crate::database::writes::insert_edges::insert_edges;
use crate::database::layered::SynthesisWrites;

/// The new edges inserted per step: the fork's chunk size (fork 4fdda779, `SynthesisStage.publish`), where the fork
/// yields to its event loop between chunks. Here every chunk is in the one transaction.
const INSERT_CHUNK: usize = 2000;

impl Store {
    /// Replace the synthesized edges with `edges` and the recorded synthesis inputs with `input_files`, in one write
    /// transaction (`Store::write_transaction`: `BEGIN IMMEDIATE`, and `Store::revision` moves on), as the fork's
    /// `SynthesisStage.publish` does: delete every edge whose metadata `is_synthesized`; insert `edges`, an edge
    /// already stored kept and counted as a duplicate (`INSERT OR IGNORE`); then rewrite `synthesis_inputs` with the
    /// distinct `input_files` that are rows of `files`, since a path the index does not hold as a file (a package
    /// directory) would break the table's foreign key (fork #2565). Any error rolls all of it back and is returned;
    /// a reader is refused with `StoreError::ReadOnly`.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`SynthesisWrites for LayeredStore`).
    pub fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SynthesisWrites::replace_synthesized_edges(layer, edges, input_files);
        }
        self.write_transaction(|rows| {
            let ids: Vec<i64> = synthesized_edges(rows, &["id", "metadata"])?
                .iter()
                .filter_map(|row| match row.get("id") {
                    Some(TypedValue::Int(id)) => Some(*id),
                    _ => None,
                })
                .collect();
            let removed_edges = delete_edge_rows(rows, &ids)?;
            let mut written = BatchReport::default();
            for chunk in edges.chunks(INSERT_CHUNK) {
                insert_edges(rows, chunk, &mut written)?;
            }
            Ok(SynthesisReplaceReport {
                removed_edges,
                inserted_edges: written.edges,
                duplicate_edges: written.duplicate_edges,
                inputs: replace_synthesis_inputs(rows, input_files)?,
            })
        })
    }
}

/// Delete every `synthesis_inputs` row, then insert each distinct path of `input_files` that `files` holds. Returns
/// the rows inserted.
fn replace_synthesis_inputs(rows: &dyn RowStore, input_files: &[&str]) -> Result<usize, StoreError> {
    rows.delete("synthesis_inputs", &StoragePredicate::IsTrue)
        .map_err(StoreError::Kit)?;
    let mut inserted = 0;
    for predicate in text_in_chunks("files", "path", input_files) {
        let indexed = rows
            .query_projected("files", &["path"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?;
        for path in indexed.into_iter().filter_map(|row| row.get("path").cloned()) {
            rows.insert("synthesis_inputs", BTreeMap::from([("file_path".to_string(), path)]))
                .map_err(StoreError::Kit)?;
            inserted += 1;
        }
    }
    Ok(inserted)
}
