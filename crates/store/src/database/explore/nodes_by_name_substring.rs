//! `Store::nodes_by_name_substring`: the reader's substring index, with the native LIKE scan as fallback.

use super::{NameSubstringMatch, NameSubstringOptions};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::query::text_column::text_column;
use crate::row::node_from_row;
use crate::row::sql_row;
use persistence_kit::{Column, StoragePredicate, TypedValue};

impl Store {
    /// `name LIKE '%' + substring + '%'`, with optional NOT LIKE prefix exclusion, kinds and languages.
    /// SQLite interprets `%` and `_` as wildcards, folds ASCII case only, and propagates read errors.
    /// Shorter names precede longer ones; equal lengths retain the statement's scan order, never lexical order.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`NodeReads
    /// for LayeredStore`).
    pub fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return NodeReads::nodes_by_name_substring(layer, substring, options);
        }
        if let Some(hits) =
            super::indexed_name_substring::indexed_name_substring(self, substring, options)?
        {
            return Ok(hits);
        }
        let name = || Column::new("nodes", "name");
        let mut terms = vec![StoragePredicate::LikePattern(name(), format!("%{substring}%"), None)];
        if options.exclude_prefix {
            terms.push(StoragePredicate::Not(Box::new(StoragePredicate::LikePattern(
                name(),
                format!("{substring}%"),
                None,
            ))));
        }
        for (column, values) in [
            (
                "kind",
                options
                    .kinds
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>(),
            ),
            (
                "language",
                options.languages.iter().map(ToString::to_string).collect(),
            ),
        ] {
            if !values.is_empty() {
                terms.push(StoragePredicate::In(
                    Column::new("nodes", column),
                    values.into_iter().map(TypedValue::Text).collect(),
                ));
            }
        }
        // The Kit accepts named columns, not length(name), as ORDER BY. Keep the native LIKE/filter scan and
        // stably sort it here; the unbounded scan preserves equal-length row order before applying LIMIT.
        let rows = self
            .rows()
            .query(
                "nodes",
                Some(&StoragePredicate::And(terms)),
                &[],
                None,
                None,
            )
            .map_err(StoreError::Kit)?;
        let mut named = Vec::with_capacity(rows.len());
        for row in rows {
            let row = sql_row(row).map_err(StoreError::Row)?;
            // SQLite length(TEXT) counts Unicode scalars and stops at the first NUL, not bytes or UTF-16 units.
            let length = text_column(&row, "name")?
                .chars()
                .take_while(|c| *c != '\0')
                .count();
            named.push((length, row));
        }
        named.sort_by_key(|(length, _)| *length);
        if options.limit >= 0 {
            named.truncate(usize::try_from(options.limit).unwrap_or(usize::MAX));
        }
        // Decode only retained nodes, as the fork maps its rows after SQL applies LIMIT.
        named
            .into_iter()
            .map(|(_, row)| {
                Ok(NameSubstringMatch {
                    node: node_from_row(&row).map_err(StoreError::Row)?,
                    score: 1.0,
                })
            })
            .collect()
    }
}
