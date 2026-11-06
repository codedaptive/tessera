//! `Store::requeue_parked_references_by_language`: reopen a language's failed references, all or by dotted part.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::shared::Language;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::projected::projected;
use crate::store::database::query::text_column::text_column;
use crate::store::database::query::text_eq::text_eq;
use crate::store::database::query::text_in_chunks::IN_CHUNK;
use crate::store::row::{RowError, SqlValue};

impl Store {
    /// Reopen failed references of `language`: `None` matches all, `Some(&[])` none, and `Some(parts)` matches
    /// any whole, case-sensitive part of `reference_name.split('.')` (including empty parts). Return the updated
    /// row count and distinct matched files in either form. Pending rows and other languages are untouched.
    /// Selection and updates share one writer transaction; only status changes, preserving the parked tails.
    pub fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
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
                let ids = chunk.iter().map(|id| TypedValue::Int(*id)).collect();
                let predicate = StoragePredicate::In(Column::new("unresolved_refs", "id"), ids);
                changed += rows
                    .update("unresolved_refs", values.clone(), &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok((changed, files))
        })
    }
}
