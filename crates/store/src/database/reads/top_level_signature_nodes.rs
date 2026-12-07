//! `TopLevelSignatureNodes for Store`: the top-level nodes of some kinds and languages whose signature mentions a name.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::{Language, Node, NodeKind};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::overlay::top_level_signature_nodes::TopLevelSignatureNodes;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::row::node_from_row;

/// Queries `nodes` by kind and language in kind, file path, start line, id order, then keeps the top-level rows
/// (`qualified_name == name`) whose signature contains one of `names`. On an overlay write handle
/// (`LayeredStore::into_store`) it answers the stack's merged view.
impl TopLevelSignatureNodes for Store {
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return TopLevelSignatureNodes::top_level_signature_nodes(layer, kinds, languages, names);
        }
        if kinds.is_empty() || languages.is_empty() || names.is_empty() {
            return Ok(Vec::new());
        }
        let predicate = StoragePredicate::And(vec![
            text_in("kind", kinds.iter().map(|k| k.as_str())),
            text_in("language", languages.iter().map(|l| l.as_str())),
        ]);
        let order = ascending("nodes", &["kind", "file_path", "start_line", "id"]);
        let nodes = query_mapped(self.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)?;
        // The Kit has no column = column term and no case-sensitive contains (LIKE ignores case and reads `_` as a
        // wildcard), so the top-level and name tests run here, as SQLite's `instr` would.
        Ok(nodes
            .into_iter()
            .filter(|node| node.qualified_name == node.name)
            .filter(|node| node.signature.as_deref().is_some_and(|s| names.iter().any(|name| s.contains(name))))
            .collect())
    }
}

/// `nodes.column IN (values)`.
fn text_in<'a>(column: &str, values: impl Iterator<Item = &'a str>) -> StoragePredicate {
    let values = values.map(|v| TypedValue::Text(v.to_string())).collect();
    StoragePredicate::In(Column::new("nodes", column), values)
}
