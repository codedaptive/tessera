//! `match_reference`: resolve one reference by name.

use super::bare_call_receiver::bare_call_receiver;
use crate::js::is_js_family;
use super::is_collapsed_self_recursion::is_collapsed_self_recursion;
use super::match_arkui_attribute::match_arkui_attribute;
use super::exact_name_memo::ExactNameMemo;
use super::call_chain::{match_dotted_call_chain, match_scoped_call_chain};
use super::dart_scope::decide_dart_reference;
use super::fuzzy::match_fuzzy;
use super::jvm_receiver::match_jvm_receiver_call;
use super::gate_language_match::gate_language_match;
use super::match_by_exact_name::match_by_exact_name;
use super::match_by_file_path::match_by_file_path;
use super::match_by_qualified_name::match_by_qualified_name;
use super::match_receiver::match_receiver;
use super::other_supertype_named::other_supertype_named;
use super::ts_this_field::{match_ts_this_field_call, ts_this_field_parts};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use crate::driver::go::GoMemo;
use crate::import_scope::is_js_out_of_repo_ref;
use crate::rust::calls::match_rust_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

fn match_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Rust => match_scoped_call_chain(r, ctx, swift),
        // Fork name-matcher.ts:32891-32906, strategy 1d (its list also has C#, Go and Dart, not routed here):
        // Objective-C's `[[X alloc] init]` is `X.alloc().init`; Java's `JavaFile.builder().build`, Kotlin's
        // `Session.open().close`, Pascal's `TFoo.Create().Run`.
        Language::Swift
        | Language::Objc
        | Language::Java
        | Language::Kotlin
        | Language::Scala
        | Language::Pascal => match_dotted_call_chain(r, ctx, swift),
        _ => None,
    }
}

/// Only languages with their complete fuzzy candidate filters ported may take the unique-name last resort.
fn has_fuzzy_match(language: Language) -> bool {
    matches!(language, Language::Swift | Language::Objc | Language::Rust)
}

/// A match on the caller itself for a call recorded by its bare name but written on something other than the
/// caller's own object (fork `isCollapsedNonRecursion`, `name-matcher.ts:4423-4427`, applied at :32275). In the JS
/// family a single `this.<field>` link whose field the caller's class declares with its own type is recursion and
/// keeps the caller (`is_collapsed_self_recursion`, :4429-4445, gate :4426); a JS `self` the file uses only as the
/// global object is another receiver (`globalThis.self`, :4352).
fn is_collapsed_self_target(found: &ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    found.target_node_id == r.from_node_id
        && bare_call_receiver(r, ctx).is_some_and(|written| {
            written.receiver != "self"
                && !(is_js_family(r.language) && is_collapsed_self_recursion(&written.links, r, ctx))
        })
}

/// An ArkTS name written with a leading dot (a chained UI attribute) answers first and alone, through the language
/// gate and the collapsed-receiver refusal (`match_arkui_attribute`, fork `name-matcher.ts:32633-32663,32270-32275`).
/// Then Rust-exclusive decisions, including authoritative no-targets; unread binding lines remain evidence for
/// shared inference. Then Dart's decided references (`decide_dart_reference`): a call through an import prefix to the
/// one declaration that import brings in, or nothing (the steps below take it when the receiver is no import prefix there,
/// or a parameter, local or member hides it), and a directive's URI to the file node of the one project file
/// it names, or nothing. Then file path (`match_by_file_path`, a path-like reference to its file node; fork
/// `name-matcher.ts:32850-32853`), qualified name, Rust scoped or Swift, Objective-C, Java, Kotlin, Scala and Pascal
/// dotted chain, then a Java, Kotlin or Scala call through its receiver's declared type (`match_jvm_receiver_call`, fork
/// `name-matcher.ts:24560-24897`), whose decided answer, an edge or no target, ends the matching (receiver, exact name
/// and fuzzy do not run after it); else receiver (`match_receiver`; a JS-family, Python, Objective-C, CFML, CFScript,
/// Dart or Go typed receiver's no-target still lets exact name run), exact
/// name, and (Swift, Objective-C, Rust) fuzzy. Rust never takes the dotted-chain strategy. A JS-family name the file
/// binds from a package outside the repository (`is_js_out_of_repo_ref`, fork name-matcher.ts:14506-14538) takes no
/// exact-name answer, unless it is a receiver-less call that a declaration of the name inside a function or method of
/// the file shadows: then exact name's answer stands only when it is one of those shadows. The fork narrows its pool to
/// the shadows before choosing; the port chooses from the full pool and keeps the answer only when it is a shadow, so
/// where a namesake outranks every shadow the port gives no edge and the fork the best shadow. A TypeScript,
/// JavaScript, TSX or JSX call named `this.<field>.<method>`, `this.#<field>.<method>` or `this.<field>[].<method>`
/// takes, after file path and qualified name, only the method on the type the caller's class, or a class it extends,
/// declares the field with: its own or up its supertypes; when that type is not found or its chain is not fully known,
/// the imported or nearest of several same-named types' declarations of it (`ts_declared_method`), else
/// `resolve_method_on_pinned_type` (`match_ts_this_field_call`, fork `name-matcher.ts:24448-24459,24961-24974`): no
/// receiver, exact-name or fuzzy match follows, so a field call the port cannot read (the private and element shapes
/// among them) has no edge. All shared answers cross the language gate.
/// After the gate, a call that matched its own caller is refused when it is written on another receiver
/// (`BGTaskScheduler.shared.register()` inside `register()`, `self.cache.lock().unwrap().clear()` inside `clear()`),
/// Rust-exclusive answers included; bare and `self.` recursion keep the caller, and in the JS family so does
/// `this.<field>.` where the field is typed as the caller's class. On the shared path a self-inheritance match falls
/// back to a unique eligible namesake, filtered by any written qualifier and preferred by same file, then by
/// conformance kind for implements; it scores 0.8 as qualified-name. The resolver memos retain scope, typed visibility,
/// the files exact-name matching reads (`exact`) and Go's (`go`); `imports` is the run's import resolver, through which
/// a JS-family typed receiver's type is pinned.
pub fn match_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &GoMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    if let Some(answer) = match_arkui_attribute(r, ctx) {
        return gate_language_match(answer, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx));
    }
    let rust_binding_line = match match_rust_call(r, RustCx { ctx, memo: rust }) {
        RustCallResult::Answer(found) => {
            return gate_language_match(found, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx));
        }
        RustCallResult::Unread(line) => Some(line),
        RustCallResult::NotApplicable => None,
    };
    // Fork name-matcher.ts:32803-32809 and import-resolver.ts:3192-3199: a Dart prefixed call or directive is decided before strategy 0.
    if let Some(answer) = decide_dart_reference(r, ctx, exact) {
        return gate_language_match(answer, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx));
    }
    // Fork name-matcher.ts:32850-32853: strategy 0, a path-like reference binds the file node it names.
    let found = match_by_file_path(r, ctx)
        .or_else(|| match_by_qualified_name(r, ctx, go))
        .or_else(|| match_chain(r, ctx, swift));
    // Fork `name-matcher.ts:24448-24459,24961-24974`: a JS-family `this` field call has the field's type or nothing.
    let found = match ts_this_field_parts(&r.reference_name, r.language) {
        Some((field, method)) => found.or_else(|| match_ts_this_field_call(field, method, r, ctx, imports)),
        // Fork `name-matcher.ts:24560-24897`: a JVM typed receiver's call is decided before the other receiver steps.
        None => match found.map(Some).or_else(|| match_jvm_receiver_call(r, ctx, swift)) {
            Some(decided) => decided,
            None => match_receiver(r, ctx, swift, rust_binding_line, imports, go)
                // Fork name-matcher.ts:14506-14538: a JS name bound from an out-of-repo package names no project
                // symbol, bar a declaration that shadows it inside a function or method of the file.
                .or_else(|| match is_js_out_of_repo_ref(r, ctx, imports, exact) {
                    None => match_by_exact_name(r, ctx, rust, exact, go),
                    Some(shadows) => (!shadows.is_empty())
                        .then(|| match_by_exact_name(r, ctx, rust, exact, go))
                        .flatten()
                        .filter(|found| shadows.contains(&found.target_node_id)),
                })
                .or_else(|| {
                    has_fuzzy_match(r.language)
                        .then(|| match_fuzzy(r, ctx, rust, go))
                        .flatten()
                }),
        },
    };
    // Fork `name-matcher.ts:32270-32275`: the language gate, then the collapsed non-recursion refusal.
    let found = gate_language_match(found, r, ctx).filter(|f| !is_collapsed_self_target(f, r, ctx))?;
    if found.target_node_id == r.from_node_id && is_inheritance_ref(r) {
        return other_supertype_named(r, ctx);
    }
    Some(found)
}
