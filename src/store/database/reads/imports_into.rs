//! `Store::imports_into`: importing edges into a target, with the source file and written module specifier.

use std::collections::HashMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::projected::projected;
use crate::store::database::query::text_column::text_column;
use crate::store::database::query::text_eq::text_eq;
use crate::store::database::query::text_in_chunks::text_in_chunks;
use crate::store::database::reads::import_into::ImportInto;
use crate::store::database::reads::json_ref_name::json_ref_name;
use crate::store::row::{RowError, SqlValue};

impl Store {
    /// Each `imports` edge into `target_id` whose stored source is outside `except_file` (the fork's
    /// `getImportsInto`). The target need not exist. No provenance filter or deduplication is applied, and order
    /// is unspecified. `ref_name` keeps only SQL TEXT, including JSON text for objects and arrays.
    pub fn imports_into(
        &self,
        target_id: &str,
        except_file: &str,
    ) -> Result<Vec<ImportInto>, StoreError> {
        let rows = self.rows();
        let rows = rows.as_ref();
        let predicate = StoragePredicate::And(vec![
            text_eq("edges", "target", target_id),
            text_eq("edges", "kind", "imports"),
        ]);
        let edges = projected(rows, "edges", &["source", "metadata"], &predicate)?;
        let ids = edges
            .iter()
            .map(|row| text_column(row, "source"))
            .collect::<Result<Vec<_>, _>>()?;
        let mut sources = HashMap::new();
        // The Kit has no join: fetch only the source context for the selected edges.
        for source in text_in_chunks("nodes", "id", &ids) {
            let predicate = StoragePredicate::And(vec![
                source,
                StoragePredicate::Neq(
                    Column::new("nodes", "file_path"),
                    TypedValue::Text(except_file.into()),
                ),
            ]);
            for row in projected(rows, "nodes", &["id", "file_path", "language"], &predicate)? {
                let language = text_column(&row, "language")?;
                let context = ImportInto {
                    file_path: text_column(&row, "file_path")?.to_owned(),
                    language: language.parse().map_err(|_| {
                        StoreError::Row(RowError::UnknownValue {
                            column: "language",
                            value: language.into(),
                        })
                    })?,
                    ref_name: None,
                };
                sources.insert(text_column(&row, "id")?.to_owned(), context);
            }
        }
        let mut found = Vec::new();
        for row in &edges {
            if let Some(context) = sources.get(text_column(row, "source")?) {
                let ref_name = match row.get("metadata") {
                    Some(SqlValue::Text(metadata)) => match json_ref_name(metadata) {
                        Some(SqlValue::Text(name)) => Some(name),
                        _ => None,
                    },
                    _ => None,
                };
                found.push(ImportInto {
                    ref_name,
                    ..context.clone()
                });
            }
        }
        Ok(found)
    }
}
