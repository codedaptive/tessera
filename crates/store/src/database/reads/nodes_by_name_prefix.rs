//! `Store::nodes_by_name_prefix`: nodes whose name starts with a prefix.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::shared::Node;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::ascending::ascending;
use crate::store::database::query::query_mapped::query_mapped;
use crate::store::row::node_from_row;

/// The upper bound the fork appends to a prefix (`prefix + '￿'`): every name that starts with the prefix and
/// continues with a character below U+FFFF sorts under it. Kept as the fork has it, so both find the same names.
const PREFIX_END: char = '\u{FFFF}';

impl Store {
    /// At most `limit` nodes whose name starts with `prefix`, ordered by name: a range on `idx_nodes_name`
    /// (`name >= prefix AND name < prefix + U+FFFF`), case-sensitive, as the fork's `getNodesByNamePrefix`. Never
    /// `LIKE`, which is case-insensitive and reads `_` in a name as a wildcard.
    pub fn nodes_by_name_prefix(
        &self,
        prefix: &str,
        limit: usize,
    ) -> Result<Vec<Node>, StoreError> {
        let name = || Column::new("nodes", "name");
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Gte(name(), TypedValue::Text(prefix.to_string())),
            StoragePredicate::Lt(name(), TypedValue::Text(format!("{prefix}{PREFIX_END}"))),
        ]);
        let order = ascending("nodes", &["name"]);
        query_mapped(
            self.rows().as_ref(),
            "nodes",
            Some(&predicate),
            &order,
            Some(limit),
            node_from_row,
        )
    }
}
