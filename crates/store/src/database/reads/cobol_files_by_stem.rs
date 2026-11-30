//! `Store::cobol_files_by_stem`: the COBOL file nodes whose basename stem is one member name.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;

impl Store {
    /// The COBOL `file` nodes whose name is `member` followed by a dot and an extension, ignoring ASCII case on both
    /// sides (`member.cpy`, `MEMBER.CBL`; ruling S-4), ordered by file path (the fork's `getCobolFilesByStem`).
    /// Every such name lowered sorts in the half-open range [`member.`, `member/`) because `/` is the byte after
    /// `.`, so this is a range seek on `idx_nodes_name_lower`, then a kind and language check.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads
    /// for LayeredStore`).
    pub fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::cobol_files_by_stem(layer, member);
        }
        let stem = member.to_ascii_lowercase();
        let name_lower = || Column::new("nodes", "name_lower");
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Gte(name_lower(), TypedValue::Text(format!("{stem}."))),
            StoragePredicate::Lt(name_lower(), TypedValue::Text(format!("{stem}/"))),
            text_eq("nodes", "kind", NodeKind::File.as_str()),
            text_eq("nodes", "language", Language::Cobol.as_str()),
        ]);
        let order = ascending("nodes", &["file_path"]);
        query_mapped(
            self.rows().as_ref(),
            "nodes",
            Some(&predicate),
            &order,
            None,
            node_from_row,
        )
    }
}
