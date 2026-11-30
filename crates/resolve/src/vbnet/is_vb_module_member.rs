//! `is_vb_module_member`: whether a value member of a VB.NET `Module` is named a given name, case aside.

use ::resolve_base::context::ResolutionContext;
use ::shared::Language;

use super::{is_vb_module, VB_VALUE_KINDS};

/// Whether a value member of a `Module` is named `head`, case aside: the nodes named `head` ignoring ASCII case
/// (fork `moduleMembersNamed`, vbnet-receivers.ts:511-517, `getNodesByLowerName`) that are VB.NET values whose parent
/// is a `Module`.
pub(crate) fn is_vb_module_member(head: &str, ctx: &dyn ResolutionContext) -> bool {
    ctx.shared_nodes_by_lower_name(head).iter().any(|n| {
        n.language == Language::Vbnet
            && VB_VALUE_KINDS.contains(&n.kind)
            && n.qualified_name
                .rsplit_once("::")
                .is_some_and(|(parent, _)| is_vb_module(parent, ctx))
    })
}
