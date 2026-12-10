//! `Store::failed_references_with_full_name`: the failed references with some full names, each with its from-node.

use std::collections::HashMap;

use ::shared::{Node, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// The failed references `failed_references_by_full_name` answers for `names` (exact `reference_name`, any kind),
    /// in its order (reference name, then row id), each paired with its stored from-node; a reference whose from-node
    /// is not stored is left out. One `nodes_by_ids` for the from-nodes. No names give no rows.
    ///
    /// It exists beside the tail-keyed `failed_references_named` because a tail does not single out every name: an
    /// ObjC selector such as `doThing:with:` is parked under the empty tail, and a dotted path such as `pkgs.foo.bar`
    /// shares its tail with every other path that ends the same way.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`LayeredStore::layered_failed_references_with_full_name`).
    pub fn failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_failed_references_with_full_name(names);
        }
        let references = self.failed_references_by_full_name(names)?;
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
