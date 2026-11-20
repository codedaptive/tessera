//! `resolve_function_value`: a `function_ref` keeps the import answer when it targets a function or method (a class
//! too in Python), else takes the function-ref matcher's.

use super::ReferenceResolver;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// An import strategy that answers node `imp` at 0.95 and admits every reference.
struct ToImp;

impl ImportStrategy for ToImp {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, "imp", 0.95, ResolvedBy::Import))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
}

/// Resolves a `function_ref` to `handler` in `file` against `nodes`: an imported node `imp` of `imported_kind` in
/// `imported_file`, and a same-file function `local` the function-ref matcher would take.
fn pick(
    language: Language,
    file: &str,
    imported_kind: NodeKind,
    imported_file: &str,
) -> Option<(String, ResolvedBy)> {
    let nodes: Vec<Node> = vec![
        node("imp", imported_kind, "handler", "x::handler", imported_file, language, 1),
        node("local", NodeKind::Function, "handler", "a::handler", file, language, 1),
    ];
    let ctx = context_of(nodes);
    let r = uref("caller", "handler", ReferenceKind::FunctionRef, file, language, 5);
    ReferenceResolver::new(&ctx)
        .with_imports(&ToImp)
        .resolve_function_value(&r)
        .map(|m| (m.target_node_id, m.resolved_by))
}

#[test]
fn zut_an_imported_function_is_kept() {
    assert_eq!(
        pick(Language::Typescript, "a/main.ts", NodeKind::Function, "x/i.ts"),
        Some(("imp".into(), ResolvedBy::Import))
    );
}

#[test]
fn zut_an_imported_class_is_kept_in_python() {
    assert_eq!(
        pick(Language::Python, "a/main.py", NodeKind::Class, "x/i.py"),
        Some(("imp".into(), ResolvedBy::Import))
    );
}

#[test]
fn zut_an_imported_class_in_typescript_falls_to_the_function_ref_matcher() {
    assert_eq!(
        pick(Language::Typescript, "a/main.ts", NodeKind::Class, "x/i.ts"),
        Some(("local".into(), ResolvedBy::FunctionRef))
    );
}
