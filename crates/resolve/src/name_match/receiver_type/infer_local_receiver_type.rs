//! `infer_local_receiver_type`: a receiver's type from its declaration in the function around the call (or, for a
//! call outside any function, the lines above it).

use super::infer_local_receiver_evidence::infer_local_receiver_evidence;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// The nearest Swift, Rust, Python, JS-family (TypeScript, JavaScript, TSX, JSX), Objective-C, CFML, Dart, Lua, Luau or
/// Go receiver type (fork `inferLocalReceiverType`; for Go only its pattern scan, the scope reader's steps being
/// `infer_go_local_receiver`'s), bounded to the enclosing function (a component-scoped CFML receiver to the
/// whole file) and preserving pattern order. Rust's shared call
/// path also keeps the declaration's evidence line so an unread shadow cannot borrow another binding's project type.
pub(crate) fn infer_local_receiver_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    infer_local_receiver_evidence(receiver, r, ctx).map(|(name, _)| name)
}
