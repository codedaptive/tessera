//! `Store::parsed_file_counts`: files and parsed files per language.

use std::collections::BTreeSet;

use ::shared::{Language, NodeKind};
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CountReads;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;

impl Store {
    /// `(language, files, parsed)` for each language with at least one file, ordered by the language's text
    /// (`Language::as_str` byte order), as the fork's `getParsedFileCounts` (src/db/queries.ts). A file is parsed
    /// when its `node_count > 1` or `nodes` holds a node in it (`file_path` = its path) whose kind is not `file`.
    /// PersistenceKit has no `GROUP BY`, so each language is counted on its own: the files with `node_count > 1`
    /// by one count, the rest by one batched probe of `nodes` per chunk of their paths, never one per file.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`CountReads
    /// for LayeredStore`).
    pub fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return CountReads::parsed_file_counts(layer);
        }
        let rows = self.rows();
        let mut counts = Vec::new();
        for language in Language::ALL.iter().copied() {
            let in_language = text_eq("files", "language", language.as_str());
            let files = rows
                .count("files", Some(&in_language))
                .map_err(StoreError::Kit)?;
            if files == 0 {
                continue;
            }
            let node_count = Column::new("files", "node_count");
            let settled = StoragePredicate::And(vec![
                in_language.clone(),
                StoragePredicate::Gt(node_count.clone(), TypedValue::Int(1)),
            ]);
            let settled = rows
                .count("files", Some(&settled))
                .map_err(StoreError::Kit)?;
            let unsettled = StoragePredicate::And(vec![
                in_language,
                StoragePredicate::Lte(node_count, TypedValue::Int(1)),
            ]);
            let paths: Vec<String> = projected(rows.as_ref(), "files", &["path"], &unsettled)?
                .iter()
                .map(|row| text_column(row, "path").map(str::to_owned))
                .collect::<Result<_, _>>()?;
            counts.push((language, files, settled + files_with_symbols(rows.as_ref(), &paths)?));
        }
        counts.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        Ok(counts)
    }
}

/// How many of `paths` have a node whose kind is not `file`: one `nodes.file_path IN (...)` query per chunk, the
/// matched paths collected into a set so a file with many nodes counts once.
fn files_with_symbols(rows: &dyn RowStore, paths: &[String]) -> Result<usize, StoreError> {
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let not_file = StoragePredicate::Neq(
        Column::new("nodes", "kind"),
        TypedValue::Text(NodeKind::File.as_str().to_string()),
    );
    let mut found = BTreeSet::new();
    for chunk in text_in_chunks("nodes", "file_path", &paths) {
        let predicate = StoragePredicate::And(vec![chunk, not_file.clone()]);
        for row in projected(rows, "nodes", &["file_path"], &predicate)? {
            found.insert(text_column(&row, "file_path")?.to_owned());
        }
    }
    Ok(found.len())
}
