//! `is_swift_call_target`: can a Swift call written this way mean this node?

use super::is_swift_member_kind::is_swift_member_kind;
use super::is_swift_target_visible::is_swift_target_visible;
use super::owner_of::owner_of;
use super::shares_receiver_word::shares_receiver_word;
use super::swift_call::SwiftCall;
use super::swift_call_kind::SwiftCallKind;
use super::swift_decl_of::swift_decl_of;
use super::swift_declares_label::swift_declares_label;
use super::swift_type_closure::swift_type_closure;
use crate::resolve::context::ResolutionContext;
use crate::resolve::swift::builtins::is_swift_std_method_name;
use crate::resolve::types::UnresolvedRef;
use crate::shared::{Node, NodeKind};

/// Whether a Swift call written as `call` (`read_swift_call`) at `r` can mean `n` (fork `isSwiftCallTarget`).
///
/// Another file's global `let`/`var` is subscripted, never called (Charts' `min(a, b)` went to a playground's
/// `let min`), and a test target's or playground's declarations are seen only from inside it. A free function is
/// reached bare, or through a chain on a capitalized receiver. A member reached bare or through `self.` belongs to a
/// type around the call or to what it inherits or conforms to; through `super.` to the latter only. A member reached
/// down a chain: of what the link before constructs, when it does; else it keeps its match unless its name is one the
/// standard types all carry (`axis.entries.removeAll()` is the array's), when the receiver must name its owner, the
/// owner must be an outside type the project only extends, or the call must give a label the member declares.
///
/// Not ported: the fork's typed-property reading of a chained receiver (`var cache: ImageCache!` making
/// `cache.imageCachedType(…)` ImageCache's), its shared member-type inference.
pub(crate) fn is_swift_call_target(
    n: &Node,
    call: &SwiftCall,
    hierarchy: &[(String, usize)],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let value = matches!(n.kind, NodeKind::Constant | NodeKind::Variable);
    if value && n.file_path != r.file_path && !call.subscript {
        return false;
    }
    if !is_swift_target_visible(&n.file_path, &r.file_path) {
        return false;
    }
    let owner = owner_of(n);
    if !is_swift_member_kind(n.kind) && !(owner.is_some() && value) {
        if n.kind != NodeKind::Function {
            return true;
        }
        let capitalized = call.receiver.starts_with(|c: char| c.is_ascii_uppercase());
        return call.kind == SwiftCallKind::Bare
            || owner.is_some()
            || (call.kind == SwiftCallKind::Chained && capitalized);
    }
    let Some(owner) = owner else {
        return true;
    };
    if call.kind == SwiftCallKind::Chained {
        if let Some(made) = &call.constructed {
            let is_function = ctx
                .get_nodes_by_name(made)
                .iter()
                .any(|f| f.kind == NodeKind::Function);
            if !is_function {
                return swift_type_closure(made, ctx).iter().any(|t| t == owner);
            }
        }
        if !is_swift_std_method_name(&n.name) {
            return true;
        }
        let last = call.receiver.rsplit('.').next().unwrap_or("");
        return (!call.receiver.is_empty() && shares_receiver_word(last, n))
            || !swift_decl_of(owner, ctx).1
            || swift_declares_label(n, &call.label, ctx);
    }
    hierarchy
        .iter()
        .find(|(t, _)| t == owner)
        .is_some_and(|(_, depth)| call.kind != SwiftCallKind::OnSuper || *depth > 0)
}
