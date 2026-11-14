//! `every_reference_kind`: the reference kinds, all of them.

use ::shared::{EdgeKind, ReferenceKind};

/// Every `ReferenceKind`: one per edge kind, and `FunctionRef`. `references_from` answers only the kinds it is
/// given, so a read of all of a node's references names them all.
pub(in crate::database) fn every_reference_kind() -> Vec<ReferenceKind> {
    EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).chain([ReferenceKind::FunctionRef]).collect()
}
