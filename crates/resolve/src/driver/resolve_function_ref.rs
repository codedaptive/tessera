//! `resolve_function_ref`: resolve a function used as a value (a callback registration).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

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
/// `matchFunctionRef`, the language-neutral part). The same file wins (0.95 alone, 0.9 among overloads, the first by
/// position); across files only an unambiguous name resolves (0.8). `this.` members and Python/Go dotted members are
/// per-language work and give `None`. A `A::b` member pointer resolves on that scope, unique or same-file.
pub(super) fn resolve_function_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    if name.starts_with("this.")
        || (matches!(r.language, Language::Python | Language::Go) && name.contains('.'))
    {
        return None;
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
    let same_file: Vec<Node> = named
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    if let Some(target) = by_position(&same_file) {
        let confidence = if same_file.len() == 1 { 0.95 } else { 0.9 };
        return Some(ResolvedRef::new(
            r,
            &target.id,
            confidence,
            ResolvedBy::FunctionRef,
        ));
    }
    match named.as_slice() {
        [only] => Some(ResolvedRef::new(r, &only.id, 0.8, ResolvedBy::FunctionRef)),
        _ => None,
    }
}
