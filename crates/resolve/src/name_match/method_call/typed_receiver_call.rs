//! `typed_receiver_call`: a member call on a receiver whose declaration gives its type.

use super::is_method_owner_kind::is_method_owner_kind;
use super::is_undeclared_type_name::is_undeclared_type_name;
use super::rust_shared_receiver_call::rust_shared_receiver_call;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_text::extract_import_mappings;
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::name_match::receiver_type::infer_local_receiver_type;
use crate::name_match::receiver_type::infer_member_receiver_type;
use crate::name_match::receiver_type::is_member_typed_language;
use crate::name_match::receiver_type::type_parameter_bound;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// The fork's `JS_BUILT_INS` (js-builtins.ts:2-8): runtime globals a receiver can be constructed from.
const JS_BUILT_INS: [&str; 30] = [
    "console", "window", "document", "global", "process", "Promise", "Array", "Object", "String", "Number",
    "Boolean", "Date", "Math", "JSON", "RegExp", "Error", "Map", "Set", "WeakMap", "WeakSet", "setTimeout",
    "setInterval", "clearTimeout", "clearInterval", "fetch", "require", "module", "exports", "__dirname",
    "__filename",
];

/// The fork's `TS_PRIMITIVE_TYPES` (js-builtins.ts:70-73): types only an annotation writes.
const TS_PRIMITIVE_TYPES: [&str; 12] = [
    "string", "number", "boolean", "bigint", "symbol", "void", "undefined", "null", "never", "unknown", "any",
    "object",
];

/// A local type, else a member type and its generic bound. Outer `None` means no evidence; `Some(None)` is a built-in
/// member or an unbounded type parameter, which cannot name a project method. The JS family and Python read locals
/// only.
fn inferred_receiver(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let member_typed = is_member_typed_language(r.language);
    let mut inferred = infer_local_receiver_type(receiver, r, ctx);
    if inferred.is_none() && member_typed {
        inferred = infer_member_receiver_type(receiver, r, ctx);
        if inferred
            .as_deref()
            .is_some_and(|t| t.starts_with(|c: char| c.is_ascii_lowercase()))
        {
            return Some(None);
        }
    }
    let type_name = inferred?;
    if member_typed
        && !ctx
            .get_nodes_by_name(&type_name)
            .iter()
            .any(is_method_owner_kind)
    {
        if let Some(bound) = type_parameter_bound(&type_name, r, ctx) {
            return Some(bound);
        }
    }
    Some(Some(type_name))
}

/// Whether the call's file imports `type_name` from a bare specifier (`import { Logger } from 'pino'`), not a relative
/// or rooted path. The fork gives a type imported from a package outside the project no edge unless a project file
/// declares that package (:24793-24817, `tsOutsideTypeDeclaration` :30952, `tsImportedTypeFile` :21300). A bare
/// specifier may also be a tsconfig alias or a workspace package the fork resolves, so the port refuses only the
/// typed step (no evidence) and leaves the call to the remaining strategies; which namesake the import pins is not
/// ported.
fn imported_from_package(type_name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    ctx.read_file(&r.file_path).is_some_and(|content| {
        extract_import_mappings(&r.file_path, &content, r.language)
            .iter()
            .any(|m| m.local_name == type_name && !m.source.starts_with(['.', '/']))
    })
}

/// A dotted call's receiver typed by its declaration, and the method looked up on that type (fork `matchMethodCall`'s
/// inference block): a local or parameter, else (member-typed languages) a field/property or its type-parameter bound.
/// Rust pairs the shared declaration with the binding line the exclusive reader could not type. `Some(answer)`
/// decides the call, including an outside type's no-target; `None` leaves the remaining shared strategies open.
/// In the JS family (TypeScript, JavaScript, TSX, JSX) a JS built-in or TS primitive type without the method is also
/// a no-target (fork :24868-24873); a type written with brackets (`Item[]`, `Element["ids"]`) is no evidence, since
/// the fork's array and indexed-property readings (:24736-24749) are not ported; so is a type the file imports from a
/// package (`imported_from_package`). The fork also pins a TS/JS type to the class the file imports (:24793-24817);
/// that pin is not ported, so any project class of that name answers. Python reads locals only and takes the generic
/// path; the fork's Python checks reached when no local type is read, pytest fixtures (:24639), a receiver naming an
/// outside module (:24648) and a module-global instance (:24653), run in `python_receiver_call`, which calls this
/// only when the driver's built-in gate (`is_python_built_in_dropped_call`) drops nothing and a local type is read.
pub(crate) fn typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
) -> Option<Option<ResolvedRef>> {
    if r.language == Language::Rust {
        return rust_shared_receiver_call(receiver, method, r, ctx, swift, rust_binding_line);
    }
    let Some(type_name) = inferred_receiver(receiver, r, ctx)? else {
        return Some(None);
    };
    let js = matches!(
        r.language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    );
    if js && (type_name.ends_with(']') || imported_from_package(&type_name, r, ctx)) {
        return None;
    }
    if let Some(found) = resolve_method_on_type(
        &type_name,
        method,
        r,
        ctx,
        swift,
        0.9,
        ResolvedBy::InstanceMethod,
    ) {
        return Some(Some(found));
    }
    if js && (JS_BUILT_INS.contains(&type_name.as_str()) || TS_PRIMITIVE_TYPES.contains(&type_name.as_str())) {
        return Some(None);
    }
    let simple = type_name.rsplit('.').next().unwrap_or(&type_name);
    is_undeclared_type_name(simple, r, ctx).then_some(None)
}
