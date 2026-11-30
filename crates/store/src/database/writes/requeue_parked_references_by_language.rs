//! `Store::requeue_parked_references_by_language`: reopen a language's failed references, all or by dotted part.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use persistence_kit::{StoragePredicate, TypedValue};

use ::shared::Language;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::database::layered::ReferenceWrites;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// Reopen failed references of `language`: `None` matches all, `Some(&[])` none, and `Some(parts)` matches
    /// any whole, case-sensitive part of `reference_name.split('.')` (including empty parts). Return the updated
    /// row count and distinct matched files in either form. Pending rows and other languages are untouched.
    /// Selection and updates share one writer transaction; only status changes, preserving the parked tails.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`ReferenceWrites for LayeredStore`).
    pub fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::requeue_parked_references_by_language(layer, language, segments);
        }
        self.write_transaction(|rows| {
            let wanted = segments.map(|parts| parts.iter().copied().collect::<HashSet<_>>());
            let mut files = BTreeSet::new();
            if wanted.as_ref().is_some_and(HashSet::is_empty) {
                return Ok((0, files));
            }
            let predicate = StoragePredicate::And(vec![
                text_eq("unresolved_refs", "status", "failed"),
                text_eq("unresolved_refs", "language", language.as_str()),
            ]);
            let mut ids = Vec::new();
            for row in projected(
                rows,
                "unresolved_refs",
                &["id", "reference_name", "file_path"],
                &predicate,
            )? {
                let name = text_column(&row, "reference_name")?;
                if wanted
                    .as_ref()
                    .is_some_and(|parts| !name.split('.').any(|part| parts.contains(part)))
                {
                    continue;
                }
                let id = match row.get("id") {
                    Some(SqlValue::Integer(id)) => *id,
                    found => {
                        return Err(StoreError::Row(RowError::WrongType {
                            column: "id",
                            expected: "integer",
                            found: found.cloned().unwrap_or(SqlValue::Null),
                        }))
                    }
                };
                ids.push(id);
                files.insert(text_column(&row, "file_path")?.to_owned());
            }
            let values =
                BTreeMap::from([("status".to_owned(), TypedValue::Text("pending".into()))]);
            let mut changed = 0;
            // Keep each update below SQLite's parameter limit; all chunks are in this same transaction.
            for chunk in ids.chunks(IN_CHUNK) {
                changed += rows
                    .update("unresolved_refs", values.clone(), &reference_ids_in(chunk))
                    .map_err(StoreError::Kit)?;
            }
            Ok((changed, files))
        })
    }
}
