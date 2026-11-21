//! `rust_shadowing_local`: the local a bare name is, where it is written.

use super::rust_scopes_of::rust_scopes_of;
use crate::rust::modules::rust_node_offset;
use crate::rust::modules::RustVisibleUse;
use crate::rust::scopes::rust_binding_at;
use crate::rust::scopes::rust_fn_at;
use crate::rust::scopes::rust_inner_block_at;
use crate::rust::scopes::RustBinding;
use crate::rust::RustCx;
use crate::rust::rust_byte_column;
use crate::rust::rust_lines_of;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::types::UnresolvedRef;
use ::shared::NodeKind;

/// Whether the name is written, as a word, between the caller's first line and the reference: a local is written
/// before the reference, in the function. The word pattern needs `name` literally, so a line without it is skipped
/// unmatched, and the pattern is built only once some line holds the name.
fn written_before(name: &str, r: &UnresolvedRef, start_line: u32, cx: RustCx) -> bool {
    let Some(lines) = rust_lines_of(&r.file_path, cx) else {
        return false;
    };
    let mut word = None;
    (start_line..=r.line).any(|l| {
        let text = lines
            .get((l as usize).wrapping_sub(1))
            .map_or("", |s| s.as_str());
        let text = if l == r.line {
            text.get(..rust_byte_column(text, r.column)).unwrap_or(text)
        } else {
            text
        };
        text.contains(name)
            && word
                .get_or_insert_with(|| {
                    cached_regex(&format!(
                        r"(?:^|[^\w$]){}(?:[^\w$]|$)",
                        regex::escape(name)
                    ))
                })
                .as_ref()
                .is_some_and(|word| word.is_match(text))
    })
}

/// The local the bare `name` at `offset` of `r`'s function is there (the fork's `rustShadowingLocal`): a parameter, a
/// `let`, a closure's, a pattern's, unless an item of the name is nearer: a block's own `use` in `visible`
/// (`fn f(take: fn()) { { use crate::util::take; take() } }`, and one in the body itself, a scope inside the
/// parameters') or a function the block declares. A nested `fn` sees no local of the function around it. `None` for
/// none, and for a reference from no function or method.
pub(crate) fn rust_shadowing_local(
    name: &str,
    r: &UnresolvedRef,
    offset: usize,
    visible: Option<&RustVisibleUse>,
    cx: RustCx,
) -> Option<RustBinding> {
    let caller = cx.ctx.get_node_by_id(&r.from_node_id)?;
    if !matches!(caller.kind, NodeKind::Function | NodeKind::Method)
        || !written_before(name, r, caller.start_line, cx)
    {
        return None;
    }
    let scopes = rust_scopes_of(&r.file_path, cx)?;
    let (local, _) = rust_binding_at(&scopes, name, offset)?;
    if rust_fn_at(&scopes, offset).is_some_and(|f| local.from < f.from) {
        return None;
    }
    if visible
        .and_then(|v| v.block)
        .is_some_and(|block| block >= local.from)
    {
        return None;
    }
    // `fn f(take: fn()) { fn take() {} take() }`: the block's own item.
    let own_item = cx.ctx.get_nodes_in_file(&r.file_path).iter().any(|n| {
        n.name == name && n.kind == NodeKind::Function && n.qualified_name != name && {
            let at = rust_node_offset(n, &scopes.line_starts, cx);
            rust_inner_block_at(&scopes, at)
                .is_some_and(|(open, close)| open >= local.from && open < offset && offset < close)
        }
    });
    (!own_item).then(|| local.clone())
}
