//! `Store::generated_paths_among`: bounded probes of the indexed generated-content signal.

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::projected::projected;
use crate::store::database::query::text_column::text_column;
use crate::store::database::query::text_eq::text_eq;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeSet;

impl Store {
    /// Only candidate paths whose stored `files.generated` flag is 1, not generated-looking path names.
    /// Deduplicated and probed in chunks of 500, as in the fork. A schema without the column yields no flags,
    /// leaving callers' path conventions intact. Missing schema is checked again, so later migrations are seen.
    pub fn generated_paths_among(&self, paths: &[&str]) -> Result<BTreeSet<String>, StoreError> {
        let unique: BTreeSet<_> = paths.iter().copied().collect();
        let mut found = BTreeSet::new();
        if unique.is_empty() {
            return Ok(found);
        }
        let rows = self.rows();
        // pragma_table_info is a table-valued PRAGMA with a hidden `arg` column, queried through the Kit's
        // normal table/column API. No raw SQL or scalar-expression identifier is passed to the Kit.
        let schema = StoragePredicate::And(vec![
            text_eq("pragma_table_info", "arg", "files"),
            text_eq("pragma_table_info", "name", "generated"),
        ]);
        if rows
            .query_projected(
                "pragma_table_info",
                &["name"],
                Some(&schema),
                &[],
                Some(1),
                None,
            )
            .map_err(StoreError::Kit)?
            .is_empty()
        {
            return Ok(found);
        }
        let unique: Vec<_> = unique.into_iter().collect();
        for chunk in unique.chunks(500) {
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("files", "generated"), TypedValue::Int(1)),
                StoragePredicate::In(
                    Column::new("files", "path"),
                    chunk
                        .iter()
                        .map(|path| TypedValue::Text((*path).into()))
                        .collect(),
                ),
            ]);
            for row in projected(rows.as_ref(), "files", &["path"], &predicate)? {
                found.insert(text_column(&row, "path")?.into());
            }
        }
        Ok(found)
    }
}
