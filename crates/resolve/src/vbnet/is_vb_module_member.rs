//! `is_vb_module_member`: whether a value member of a VB.NET `Module` is named a given name, case aside.

use ::resolve_base::context::ResolutionContext;
use ::shared::Language;

use super::{is_vb_module, VB_VALUE_KINDS};

/// Whether a value member of a `Module` is named `head`, case aside. The fork looks the name up lowercased
/// (`getNodesByLowerName`, vbnet-receivers.ts:512); `ResolutionContext` has only an exact-name lookup, so this looks up
/// each spelling of `head` as written, all lower, all upper, and with its first letter lowered or uppered, and keeps
/// the nodes whose name equals `head` ignoring ASCII case. A member spelled in another mixed case (`wIN32` for
/// `Win32`) is not seen; matching it as the fork does needs a lowercased-name lookup on `ResolutionContext`.
pub(crate) fn is_vb_module_member(head: &str, ctx: &dyn ResolutionContext) -> bool {
    let mut spellings = vec![
        head.to_string(),
        head.to_ascii_lowercase(),
        head.to_ascii_uppercase(),
        with_first(head, char::to_ascii_lowercase),
        with_first(head, char::to_ascii_uppercase),
    ];
    spellings.sort();
    spellings.dedup();
    spellings
        .iter()
        .flat_map(|s| ctx.get_nodes_by_name(s))
        .any(|n| {
            n.name.eq_ignore_ascii_case(head)
                && n.language == Language::Vbnet
                && VB_VALUE_KINDS.contains(&n.kind)
                && n.qualified_name
                    .rsplit_once("::")
                    .is_some_and(|(parent, _)| is_vb_module(parent, ctx))
        })
}

/// `name` with its first character passed through `change`.
fn with_first(name: &str, change: fn(&char) -> char) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| change(&first).to_string() + chars.as_str())
        .unwrap_or_default()
}
