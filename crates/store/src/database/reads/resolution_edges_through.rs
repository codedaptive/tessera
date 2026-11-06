//! `Store::resolution_edges_through`: resolution edges written through names, with each target's file.

use std::collections::{HashMap, HashSet};

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::shared::Provenance;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::projected::projected;
use crate::store::database::query::text_column::text_column;
use crate::store::database::query::text_eq::text_eq;
use crate::store::database::query::text_in_chunks::text_in_chunks;
use crate::store::database::reads::edge_source_nodes::edge_source_nodes;
use crate::store::database::reads::json_ref_name::json_ref_name;
use crate::store::database::reads::resolution_edge::ResolutionEdge;
use crate::store::database::reads::through_names::through_names;
use crate::store::row::{edge_from_row, sql_row, RowError, SqlValue};

impl Store {
    /// Edges from stored nodes in `file_path` whose extracted `refName` is in `names`, or has a nonempty prefix
    /// before its first dot in `names` (the fork's `THROUGH_NAMES`). Both endpoints must exist. `contains` and
    /// heuristic edges are excluded; NULL provenance is kept. Order is unspecified, as in the fork's query.
    pub fn resolution_edges_through(
        &self,
        file_path: &str,
        names: &[&str],
    ) -> Result<Vec<(ResolutionEdge, String)>, StoreError> {
        let wanted: HashSet<_> = names.iter().copied().collect();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self.rows();
        let rows = rows.as_ref();
        let predicate = text_eq("nodes", "file_path", file_path);
        let sources = projected(rows, "nodes", &["id"], &predicate)?;
        let ids = sources
            .iter()
            .map(|row| text_column(row, "id"))
            .collect::<Result<Vec<_>, _>>()?;
        let mut edges = Vec::new();
        for source in text_in_chunks("edges", "source", &ids) {
            let provenance = Column::new("edges", "provenance");
            let predicate = StoragePredicate::And(vec![
                source,
                StoragePredicate::Neq(
                    Column::new("edges", "kind"),
                    TypedValue::Text("contains".into()),
                ),
                StoragePredicate::Or(vec![
                    StoragePredicate::IsNull(provenance.clone()),
                    StoragePredicate::Neq(
                        provenance,
                        TypedValue::Text(Provenance::Heuristic.as_str().into()),
                    ),
                ]),
            ]);
            for row in rows
                .query("edges", Some(&predicate), &[], None, None)
                .map_err(StoreError::Kit)?
            {
                let row = sql_row(row).map_err(StoreError::Row)?;
                let Some(SqlValue::Text(metadata)) = row.get("metadata") else {
                    continue;
                };
                let Some(name) = json_ref_name(metadata) else {
                    continue;
                };
                if !through_names(&name, &wanted) {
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
                edges.push((id, edge_from_row(&row).map_err(StoreError::Row)?));
            }
        }
        let sources = edge_source_nodes(rows, &edges)?;
        let ids: Vec<_> = edges.iter().map(|(_, edge)| edge.target.as_str()).collect();
        let mut targets = HashMap::new();
        for predicate in text_in_chunks("nodes", "id", &ids) {
            for row in projected(rows, "nodes", &["id", "file_path"], &predicate)? {
                targets.insert(
                    text_column(&row, "id")?.to_owned(),
                    text_column(&row, "file_path")?.to_owned(),
                );
            }
        }
        Ok(edges
            .into_iter()
            .filter_map(|(edge_id, edge)| {
                let (source_file_path, source_language) = sources.get(&edge.source)?.clone();
                let target_file_path = targets.get(&edge.target)?.clone();
                Some((
                    ResolutionEdge {
                        edge_id,
                        edge,
                        source_file_path,
                        source_language,
                    },
                    target_file_path,
                ))
            })
            .collect())
    }
}
