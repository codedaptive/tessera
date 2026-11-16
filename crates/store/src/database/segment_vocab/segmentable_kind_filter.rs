//! `segmentable_kind_filter`: the nodes whose kind `is_segmentable_kind` accepts, as a Kit predicate.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::NodeKind;
use crate::database::segment_vocab::is_segmentable_kind::is_segmentable_kind;

/// `nodes.kind NOT IN (...)` over the kinds `is_segmentable_kind` refuses (`file`, `import`): the fork's
/// `kind NOT IN ('file', 'import')` in its rebuild page and prune. Built from the gate, so the reads cannot drift
/// from the node write.
pub(in crate::database) fn segmentable_kind_filter() -> StoragePredicate {
    let refused = NodeKind::ALL
        .iter()
        .filter(|kind| !is_segmentable_kind(**kind))
        .map(|kind| TypedValue::Text(kind.as_str().to_string()))
        .collect();
    StoragePredicate::Not(Box::new(StoragePredicate::In(Column::new("nodes", "kind"), refused)))
}
