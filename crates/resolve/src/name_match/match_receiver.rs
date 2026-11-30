//! `match_receiver`: the receiver step of a reference's name match.

use super::go_receiver::go_receiver;
use super::is_browser_host_global::is_browser_host_global;
use super::lua::match_lua_receiver;
use super::match_class_method::match_class_method;
use super::method_call::{
    match_method_call, match_new_receiver_call, objc_receiver_call, receiver_name_guesses, split_method_ref,
    typed_receiver_call,
};
use super::receiver_type::{infer_local_receiver_type, python_receiver_call};
use crate::driver::go::GoMemo;
use crate::python::attr_call::match_python_factory_chain;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

/// The receiver step. Swift and Rust, whose exclusive receiver guards are ported, take `match_method_call`: its
/// typed-receiver step, then the receiver-name guesses (`receiver_name_guesses`, fork name-matcher.ts:25106-25546).
/// TypeScript, JavaScript, TSX and JSX first send a constructor receiver, a name starting `new ` and holding `().`, to
/// `match_new_receiver_call`, whose answer ends the receiver step (the fork's gate in `matchReference`,
/// :32915-32929, takes no later strategy; here exact name still runs after a `None` but no node carries such a name;
/// the fork's Java and C# branch, :31204-31206, is not ported). Their other calls: a dotted call on a browser host
/// object the file neither binds nor imports takes no receiver match (:24479); a dotted receiver typed by its
/// declaration decides when it can (`typed_receiver_call`), a no-target included; otherwise `match_class_method`,
/// then the receiver-name guesses. Python takes `python_receiver_call` for a dotted call whose receiver is one name
/// (`kit.send`): a call the fork's driver drops as built-in (`str.join`, or `backend.write` with no class `Backend` and no imported
/// project module `backend`; index.ts:3780-3818) takes none of its steps and goes on to
/// `match_class_method`, the fork's way back for it (name-matcher.ts:28892) not being ported; else a local type read
/// decides as the typed-receiver step does; else a pytest fixture's class (:24639), a receiver naming an outside
/// module (no edge, :24648) and a module-level instance of the file (:24653-24656, an edge only when it reaches one
/// node). A receiver with a `.` of its own is not inferred locally (fork `pythonAttrReceiver`, :24503-24504): a call
/// the driver drops as built-in (its receiver's first segment, index.ts:1774-1777, :3780-3818) goes on to
/// `match_class_method`; else the attribute's type decides (`match_python_attr_call`, the fork's branch
/// :24985-25001), an edge or no edge. A Python call left open goes on to `match_class_method`, then the receiver-name
/// guesses, which refuse a call the driver drops as built-in. A Python name holding `().` (`Handler().execute`,
/// `make_client().send`) takes `match_python_factory_chain` alone, and its answer, an edge or none, ends the
/// receiver step, as the fork's gate (:32915-32929) returns for it on every outcome; the fork's store-accessor
/// fallback for it (`matchStoreAccessorChain`, :31144-31160, `get().m` and `getState().m`) is not ported.
/// Objective-C takes `objc_receiver_call` for a dotted call
/// (a local, parameter, ivar or property's class decides as the typed-receiver step does, a no-target included);
/// otherwise `match_class_method`, then the receiver-name guesses (the fork runs `matchMethodCall`'s strategies for it,
/// :32932, :25099-25546). CFML, CFScript and Dart take `typed_then_guesses` (the fork sends them through
/// `matchMethodCall`, :32931-32932): a dotted receiver typed by its declaration decides when it can
/// (`typed_receiver_call`, a no-target included), else `match_class_method`, then the receiver-name guesses. Lua and
/// Luau take the same steps in `match_lua_receiver`, which also splits the `receiver:method` call. Go takes
/// `go_receiver`: its typed steps, then `match_class_method` and the receiver-name guesses for a call they leave open
/// (a call through a standard-library package name is dropped by the driver before this step). Other languages take
/// `match_class_method`. `go` is the run's Go memo.
pub(super) fn match_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
    imports: &JsImportResolver,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift | Language::Rust => match_method_call(r, ctx, swift, rust_binding_line, imports),
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx => {
            if r.reference_name.starts_with("new ") && r.reference_name.contains("().") {
                return match_new_receiver_call(r, ctx, swift, imports);
            }
            match js_typed_receiver(r, ctx, swift, imports) {
                Some(answer) => answer,
                None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, imports)),
            }
        }
        Language::Python => python_receiver(r, ctx, swift, imports),
        Language::Objc => match split_method_ref(&r.reference_name)
            .filter(|(_, _, dotted)| *dotted)
            .and_then(|(receiver, method, _)| objc_receiver_call(receiver, method, r, ctx, swift))
        {
            Some(answer) => answer,
            None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, imports)),
        },
        Language::Cfml | Language::Cfscript | Language::Dart => typed_then_guesses(r, ctx, swift, imports),
        Language::Lua | Language::Luau => match_lua_receiver(r, ctx, swift, imports),
        Language::Go => go_receiver(r, ctx, go, imports),
        _ => match_class_method(r, ctx),
    }
}

/// A dotted call's answer from `typed_receiver_call` when it decides one, a no-target included; else
/// `match_class_method`, then the receiver-name guesses. The receiver step of CFML, CFScript and Dart, whose receiver
/// types `typed_receiver_call` reads through `infer_local_receiver_type`.
fn typed_then_guesses(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    match split_method_ref(&r.reference_name)
        .filter(|(_, _, dotted)| *dotted)
        .and_then(|(receiver, method, _)| typed_receiver_call(receiver, method, r, ctx, swift, None, imports))
    {
        Some(answer) => answer,
        None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, imports)),
    }
}

/// The Python receiver step: a name holding `().` takes `match_python_factory_chain` alone; any other takes
/// `python_typed_receiver`, and a call it leaves open `match_class_method`, then the receiver-name guesses.
fn python_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    if r.reference_name.contains("().") {
        return match_python_factory_chain(r, ctx);
    }
    match python_typed_receiver(r, ctx, swift, imports) {
        Some(answer) => answer,
        None => match_class_method(r, ctx).or_else(|| guesses(r, ctx, imports)),
    }
}

/// The receiver-name guesses (`receiver_name_guesses`) for a call `split_method_ref` splits; none for one it does not.
fn guesses(r: &UnresolvedRef, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    receiver_name_guesses(receiver, method, dotted, r, ctx, imports)
}

/// A JS-family dotted call's decided answer: `Some(None)` for a browser host global's call, else what
/// `typed_receiver_call` decides; `None` leaves the call open.
fn js_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && is_browser_host_global(receiver, r, ctx) {
        return Some(None);
    }
    typed_receiver_call(receiver, method, r, ctx, swift, None, imports)
}

/// A Python dotted call's decided answer: from `python_receiver_call` for a receiver that is one name; for one with a
/// `.` of its own, none when the driver drops the call as built-in (`is_python_built_in_dropped_call`), else what
/// `match_python_attr_call` decides. `None` leaves the call open.
fn python_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if !receiver.contains('.') {
        return python_receiver_call(receiver, method, r, ctx, swift, imports);
    }
    if crate::python::builtins::is_python_built_in_dropped_call(r, ctx) {
        return None;
    }
    crate::python::attr_call::match_python_attr_call(receiver, method, r, ctx, &|head| {
        infer_local_receiver_type(head, r, ctx)
    })
}
