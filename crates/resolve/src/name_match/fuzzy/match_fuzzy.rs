//! `match_fuzzy`: the last resort, one callable by the name alone.

use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::name_match::exact_name_filters::is_cfml_method_in_scope;
use crate::name_match::method_call::rust_std_method_name;
use crate::name_match::ExactNameMemo;
use crate::name_match::visibility::is_lexically_reachable;
use crate::name_match::visibility::is_visible_across_files;
use crate::objc::ObjcSite;
use crate::rust::call_shape::is_rust_call_target;
use crate::rust::call_shape::rust_call_shape;
use crate::rust::scope::is_rust_name_in_scope;
use crate::rust::types::rust_captures;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::swift::call_shape::SwiftCallSite;
use ::resolve_base::types::is_case_insensitive_language;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Whether `n` may be what `r` names on the fuzzy path: a function, method or class (an `instantiates` never makes a
/// method), passing the Objective-C site filters (`ObjcSite`: C call syntax, sends to `self`/`super`, a source
/// file's own C types and globals) and the Swift one (`SwiftCallSite`); a value reference stays in its language family.
fn admits(
    n: &Node,
    r: &UnresolvedRef,
    objc: &ObjcSite,
    swift: &SwiftCallSite,
    ctx: &dyn ResolutionContext,
) -> bool {
    let value_ref = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::References) | ReferenceKind::FunctionRef
    );
    let made = r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates);
    matches!(
        n.kind,
        NodeKind::Function | NodeKind::Method | NodeKind::Class
    ) && !(made && n.kind == NodeKind::Method)
        && objc.admits(n)
        && swift.admits(n, ctx)
        && (!value_ref || same_language_family(n.language, r.language))
}

/// Resolves by name as a last resort (fork `matchFuzzy`, with Swift, Objective-C and Rust filters): Rust's scope and
/// original-source call shape filter candidates before unique-survivor selection. Of the admitted candidates, the
/// reference's own language's if it has any, else all. Exactly one is taken,
/// at 0.5 (0.3 from another language), and only when the reference's file can name it (`is_visible_across_files`)
/// and its scope reaches it (`is_lexically_reachable`); the visibility check reads Go package clauses through the
/// caller's `go` memo. Those checks sit on the one survivor, never on the set:
/// dropping an unreachable namesake from a crowd would leave a lone guess and hand it every call of the name (vite's
/// `resolve`, #1709).
///
/// Names match exactly for a case-sensitive language and ASCII case aside for PHP, Pascal, CFML/CFScript/CFQuery,
/// COBOL and VB.NET (`is_case_insensitive_language`; fork name-matcher.ts:32091-32094 and :32139): a Rust `bytes`
/// never names `Bytes`, a PHP `formatprice` names `FormatPrice`. A bare CFML/CFScript call keeps only the methods
/// `is_cfml_method_in_scope` admits (fork :32109, :32152): in a component, its own or its parents'. The fork's other
/// languages' filters (Go, Python, Java, Kotlin, Dart, Ruby, VB.NET, C#, Scala, PHP, R, Solidity, C++ and the JS/TS
/// guards) come with their features. The caller (`match_reference`'s `has_fuzzy_match`) lets only Swift, Objective-C
/// and Rust references reach this matcher, so the case fold and the CFML filter are not reached through the pipeline
/// today.
pub(crate) fn match_fuzzy(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    rust: &RustMemo,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let objc = ObjcSite::read(r, ctx);
    let swift = SwiftCallSite::read(r, ctx);
    let rust_bare = r.language == Language::Rust
        && rust_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name).is_some();
    let shape = rust_call_shape(r, ctx);
    let named = if is_case_insensitive_language(r.language) {
        ctx.shared_nodes_by_lower_name(&r.reference_name)
    } else {
        ctx.shared_nodes_by_name(&r.reference_name)
    };
    let cfml_bare = matches!(r.language, Language::Cfml | Language::Cfscript)
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && rust_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name).is_some();
    let memo = cfml_bare.then(ExactNameMemo::default);
    let cfml_scope = memo.as_ref().map(|memo| is_cfml_method_in_scope(r, ctx, memo));
    let admitted: Vec<&Node> = named
        .iter()
        .filter(|n| admits(n, r, &objc, &swift, ctx))
        .filter(|n| n.kind != NodeKind::Method || cfml_scope.as_ref().is_none_or(|in_scope| in_scope(n)))
        .filter(|n| !rust_bare || is_rust_name_in_scope(n, r, RustCx { ctx, memo: rust }))
        .filter(|n| is_rust_call_target(n, shape.as_ref(), rust_std_method_name(&n.name)))
        .collect();
    let own = admitted.iter().filter(|n| n.language == r.language).count();
    let mut pool = admitted
        .iter()
        .filter(|n| own == 0 || n.language == r.language);
    let (Some(only), None) = (pool.next(), pool.next()) else {
        return None;
    };
    if !is_visible_across_files(only, r, ctx, go) || !is_lexically_reachable(only, r, ctx) {
        return None;
    }
    let confidence = if only.language == r.language {
        0.5
    } else {
        0.3
    };
    Some(ResolvedRef::new(r, &only.id, confidence, ResolvedBy::Fuzzy))
}
