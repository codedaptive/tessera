//! `resolve_function_ref`: resolve a function used as a value (a callback registration).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

use super::swift_implicit_self_methods::swift_implicit_self_methods;

/// In these languages a bare identifier is a free function only: methods need a receiver (fork `bareFnOnly`).
fn bare_function_only(language: Language) -> bool {
    use ::shared::language::Language::*;
    matches!(
        language,
        Typescript | Tsx | Javascript | Jsx | Arkts | Cpp | Python | Php
    )
}

fn by_position(pool: &[Node]) -> Option<&Node> {
    pool.iter()
        .reduce(|a, b| if a.start_line <= b.start_line { a } else { b })
}

fn qualified_member(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let member = r.reference_name.rsplit("::").next()?;
    let scoped: Vec<Node> = ctx
        .get_nodes_by_name(member)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
        .filter(|n| same_language_family(n.language, r.language) && n.id != r.from_node_id)
        .filter(|n| {
            n.qualified_name == r.reference_name
                || n.qualified_name
                    .ends_with(&format!("::{}", r.reference_name))
        })
        .collect();
    let same_file: Vec<Node> = scoped
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    if same_file.is_empty() && scoped.len() != 1 {
        return None;
    }
    let pool = if same_file.is_empty() {
        &scoped
    } else {
        &same_file
    };
    Some(ResolvedRef::new(
        r,
        &by_position(pool)?.id,
        0.9,
        ResolvedBy::FunctionRef,
    ))
}

/// Resolves a `function_ref` by exact name, function targets only (methods too outside `bare_function_only`
/// languages, classes too in Python), same language family, never the registering node itself (fork
/// `matchFunctionRef`, the language-neutral part). Only candidates lexically reachable from the reference count: a
/// function nested in another is in scope only in there. The same file wins (0.95 alone, 0.9 among overloads, the
/// first by position); across files only an unambiguous name resolves (0.8), and an unreachable namesake still makes
/// the name ambiguous. In Swift a bare name reaches a method only through implicit `self`: methods outside the type
/// around the reference are dropped (all of them in top-level code), and `None` if nothing is left; a same-file pool of
/// several methods and nothing else is an overload family and gives `None` too. `this.` members and Go dotted members
/// give `None`; a Python dotted member goes to `match_python_member_function_ref` (fork name-matcher.ts:1529-1531),
/// which takes `self.`/`cls.` members of the enclosing class. A `A::b` member pointer resolves on that scope, unique
/// or same-file.
pub(super) fn resolve_function_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    if name.starts_with("this.") || (r.language == Language::Go && name.contains('.')) {
        return None;
    }
    if r.language == Language::Python && name.contains('.') {
        return crate::python::match_python_member_function_ref(r, ctx);
    }
    if name.contains("::") {
        return qualified_member(r, ctx);
    }
    let methods_ok = !bare_function_only(r.language);
    let classes_ok = r.language == Language::Python;
    let named: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            (n.kind == NodeKind::Function
                || (methods_ok && n.kind == NodeKind::Method)
                || (classes_ok && n.kind == NodeKind::Class))
                && same_language_family(n.language, r.language)
                && n.id != r.from_node_id
        })
        .collect();
    // A function declared inside another is in scope only in there (fork `name-matcher.ts:1601-1608`).
    let mut candidates: Vec<Node> = named
        .iter()
        .filter(|n| crate::name_match::is_lexically_reachable(n, r, ctx))
        .cloned()
        .collect();
    if r.language == Language::Swift && candidates.iter().any(|n| n.kind == NodeKind::Method) {
        candidates = swift_implicit_self_methods(candidates, r, ctx);
        if candidates.is_empty() {
            return None;
        }
    }
    let same_file: Vec<Node> = candidates
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    // Several same-file Swift methods named alike are an overload family: a bare name hitting it is almost always a
    // same-named parameter, not a method value (fork `name-matcher.ts:1657-1667`).
    if r.language == Language::Swift
        && same_file.len() > 1
        && same_file.iter().all(|n| n.kind == NodeKind::Method)
    {
        return None;
    }
    if let Some(target) = by_position(&same_file) {
        let confidence = if same_file.len() == 1 { 0.95 } else { 0.9 };
        return Some(ResolvedRef::new(
            r,
            &target.id,
            confidence,
            ResolvedBy::FunctionRef,
        ));
    }
    // An unreachable namesake still counts against a lone cross-file guess: a name several functions use for
    // themselves is as likely a local's (fork `name-matcher.ts:1688`).
    match (candidates.as_slice(), named.len()) {
        ([only], 1) => Some(ResolvedRef::new(r, &only.id, 0.8, ResolvedBy::FunctionRef)),
        _ => None,
    }
}
