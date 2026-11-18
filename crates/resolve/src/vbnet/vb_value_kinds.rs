//! `VB_VALUE_KINDS`: the kinds of VB.NET member a name can read as a value, or run.

use ::shared::NodeKind;

/// The kinds of member a name can read as a value, or run: the fork's `VB_VALUE_KINDS` and `method`
/// (vbnet-receivers.ts:1032).
pub(crate) const VB_VALUE_KINDS: [NodeKind; 5] = [
    NodeKind::Field,
    NodeKind::Property,
    NodeKind::Constant,
    NodeKind::Variable,
    NodeKind::Method,
];
