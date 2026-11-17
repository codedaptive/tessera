//! `match_receiver`: the receiver step of a reference's name match.

use super::is_browser_host_global::is_browser_host_global;
use super::match_class_method::match_class_method;
use super::method_call::{match_method_call, split_method_ref, typed_receiver_call};
use super::receiver_type::python_receiver_call;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

/// The receiver step. Swift and Rust, whose exclusive receiver guards are ported, take `match_method_call` with its
/// receiver-name guesses. TypeScript, JavaScript, TSX and JSX take only its typed-receiver step (fork
/// `matchMethodCall`): a dotted call on a browser host object the file neither binds nor imports takes no receiver
/// match (:24479); a dotted receiver typed by its declaration decides when it can (`typed_receiver_call`), a no-target
/// included; otherwise `match_class_method`. Python takes `python_receiver_call` for a dotted call whose receiver is
/// one name (`kit.send`): a call the fork's driver drops as built-in (`str.join`, or `backend.write` with no class
/// `Backend`; index.ts:3780-3818, the project-module keep not ported) takes none of its steps and goes on to
/// `match_class_method`, the fork's way back for it (name-matcher.ts:28892) not being ported; else a local type read
/// decides as the typed-receiver step does; else a pytest fixture's class (:24639), a receiver naming an outside
/// module (no edge, :24648) and a module-level instance of the file
/// (:24653-24656, an edge only when it reaches one node); otherwise `match_class_method`. A receiver with a `.` of
/// its own is not inferred locally (fork `pythonAttrReceiver`, :24503). Until FO-6e-2 lands, Python attribute calls
/// (`self.h.execute`, fork `matchPythonAttrCall` :28781) are not ported; they keep `match_class_method`. Other
/// languages take `match_class_method`.
pub(super) fn match_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift | Language::Rust => match_method_call(r, ctx, swift, rust_binding_line),
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx => {
            match js_typed_receiver(r, ctx, swift) {
                Some(answer) => answer,
                None => match_class_method(r, ctx),
            }
        }
        Language::Python => match python_typed_receiver(r, ctx, swift) {
            Some(answer) => answer,
            None => match_class_method(r, ctx),
        },
        _ => match_class_method(r, ctx),
    }
}

/// A JS-family dotted call's decided answer: `Some(None)` for a browser host global's call, else what
/// `typed_receiver_call` decides; `None` leaves the call open.
fn js_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && is_browser_host_global(receiver, r, ctx) {
        return Some(None);
    }
    typed_receiver_call(receiver, method, r, ctx, swift, None)
}

/// A Python dotted call's decided answer from `python_receiver_call`, for a receiver that is one name; `None` leaves
/// the call open.
fn python_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted || receiver.contains('.') {
        return None;
    }
    python_receiver_call(receiver, method, r, ctx, swift)
}
