//! `Store::resolution_edges_by_target_name`: the resolution edges into nodes of given names, for a sync's rebind.

use std::collections::HashMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::Provenance;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::reads::edge_source_nodes::edge_source_nodes;
use crate::database::reads::id_and_edge::id_and_edge;
use crate::database::reads::ranked_resolution_edges::ranked_resolution_edges;
use crate::database::reads::resolution_edge::ResolutionEdge;
use crate::row::SqlValue;

impl Store {
    /// The edges whose target node is named one of `names` (exactly, as `nodes_by_name`), leaving out edges a
    /// synthesizer made (`provenance` `heuristic`): the fork's `getResolutionEdgesByTargetName`, which a sync reads
    /// after `names` gained or lost a definition. A name whose edges number more than `per_name_ceiling` is left out
    /// whole (the fork's default is 500); with `counted_up_to_edge_id`, only edges up to that id count toward it,
    /// and later ones are still returned under a name that stays below it, but a name none of whose edges count is
    /// left out, as the fork's `GROUP BY` gives it no row. An edge whose source node is not stored counts but is not
    /// returned, as the fork's join drops it. A repeated name is read once.
    ///
    /// Order: by name as `kept_target_names` orders them (byte-wise up to 500 names; past that, the fork's
    /// 500-name chunks), then target node in row order, then edge kind (byte-wise), then edge id. The fork's query
    /// has no `ORDER BY`; this is the order its plan walks (the sorted `IN` list, `idx_nodes_name` on `name`, then
    /// `idx_edges_target_kind`), made explicit. No names read nothing.
    /// The count, kept names and order are `ranked_resolution_edges`.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view with layered edge
    /// ids, the ids the handle's row-id writes (`replace_edges_with_references`, `delete_edges_by_id`) take
    /// (`LayeredStore::layered_resolution_edges_by_target_name`); there a target's place is its layered node row id
    /// (`LayeredRowIds::node_row_ids`), the id the merged node catalog gives it.
    pub fn resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_resolution_edges_by_target_name(names, per_name_ceiling, counted_up_to_edge_id);
        }
        let rows = self.rows();
        let rows = rows.as_ref();
        // Target id -> (name, node row id).
        let mut targets: HashMap<String, (String, i64)> = HashMap::new();
        for predicate in text_in_chunks("nodes", "name", names) {
            for row in projected(rows, "nodes", &["row_id", "id", "name"], &predicate)? {
                if let (
                    Some(SqlValue::Text(id)),
                    Some(SqlValue::Text(name)),
                    Some(SqlValue::Integer(row_id)),
                ) = (row.get("id"), row.get("name"), row.get("row_id"))
                {
                    targets.insert(id.clone(), (name.clone(), *row_id));
                }
            }
        }
        let ids: Vec<&str> = targets.keys().map(String::as_str).collect();
        let mut edges = Vec::new();
        for into in text_in_chunks("edges", "target", &ids) {
            let predicate = StoragePredicate::And(vec![into, not_heuristic()]);
            edges.extend(query_mapped(
                rows,
                "edges",
                Some(&predicate),
                &[],
                None,
                id_and_edge,
            )?);
        }
        ranked_resolution_edges(names, per_name_ceiling, counted_up_to_edge_id, &targets, edges, |kept| {
            edge_source_nodes(rows, kept)
        })
    }
}

/// `provenance IS NULL OR provenance != 'heuristic'`, as the fork writes it (a plain `!=` drops NULLs).
fn not_heuristic() -> StoragePredicate {
    let provenance = || Column::new("edges", "provenance");
    StoragePredicate::Or(vec![
        StoragePredicate::IsNull(provenance()),
        StoragePredicate::Neq(
            provenance(),
            TypedValue::Text(Provenance::Heuristic.as_str().into()),
        ),
    ])
}

