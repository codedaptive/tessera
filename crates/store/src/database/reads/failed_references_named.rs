//! `Store::failed_references_named`: the failed references with some name tails, each with its from-node.

use std::collections::HashMap;

use persistence_kit::StoragePredicate;

use ::shared::{Node, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::unresolved_reference_from_row;

impl Store {
    /// The `unresolved_refs` rows with status `failed` whose `name_tail` is any of `tails` (any kind, any language),
    /// each with its `row_id` and paired with its stored from-node; a reference whose from-node is not stored is
    /// left out (the fork's `failedRefsNamed`, an inner join of `unresolved_refs` on `nodes`). The tail a caller
    /// groups by is `crate::reference_tail::reference_name_tail(reference_name, Some(kind))`, what
    /// `park_references` wrote. Ordered by name tail, then row id; the fork has no ORDER BY (its caller sorts).
    /// One query per `IN_CHUNK` distinct tails (the fork chunks by 500; there is no LIMIT, so the rows are the
    /// same); `text_in_chunks` sorts the tails before chunking, so concatenating the chunks keeps the order. Then
    /// one `nodes_by_ids` for the from-nodes. No tails give no rows.
    pub fn failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let order = ascending("unresolved_refs", &["name_tail", "id"]);
        let failed = text_eq("unresolved_refs", "status", "failed");
        let mut references = Vec::new();
        for named in text_in_chunks("unresolved_refs", "name_tail", tails) {
            let predicate = StoragePredicate::And(vec![named, failed.clone()]);
            references.extend(query_mapped(
                self.rows().as_ref(),
                "unresolved_refs",
                Some(&predicate),
                &order,
                None,
                unresolved_reference_from_row,
            )?);
        }
        let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
        let nodes: HashMap<String, Node> = self
            .nodes_by_ids(&from_ids)?
            .into_iter()
            .map(|node| (node.id.clone(), node))
            .collect();
        Ok(references
            .into_iter()
            .filter_map(|reference| {
                let node = nodes.get(&reference.from_node_id)?.clone();
                Some((reference, node))
            })
            .collect())
    }
}
