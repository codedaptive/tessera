//! ImportStrategy dispatch for JVM and existing ESM callers.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project};
use crate::driver::ImportStrategy;
use crate::test_support::{context_of, node, uref};
use crate::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn reference(name: &str, path: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(EdgeKind::Imports), path, language, 1)
}

#[test]
fn jvm_strategy_dispatch_resolves_java_fqn() {
    // Fork import-resolver.ts:2658-2696.
    let foo = node("foo", NodeKind::Class, "Foo", "com.acme::Foo", "src/Foo.java", Language::Java, 1);
    let ctx = context_of(vec![foo]);
    let r = reference("com.acme.Foo", "src/Use.java", Language::Java);
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "foo");
    assert_eq!(found.confidence, 0.95);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn jvm_strategy_dispatch_preserves_typescript_imports() {
    // Fork import-resolver.ts:2663; non-JVM references retain the existing ESM strategy.
    let ctx = project(
        &[("a.ts", "export function f() {}\n"), ("use.ts", "import { f } from './a';\n")],
        vec![decl(NodeKind::Function, "f", "a.ts", 1, true)],
    );
    let r = reference("f", "use.ts", Language::Typescript);
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "f@a.ts:1");
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}
