//! `resolve_via_import` and the strategy's `admits`: what the driver asks of the import resolver.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project};
use crate::driver::ImportStrategy;
use crate::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn calls(name: &str) -> crate::types::UnresolvedRef {
    uref(
        "caller",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        3,
    )
}

fn imports(name: &str) -> crate::types::UnresolvedRef {
    uref(
        "use.ts",
        name,
        ReferenceKind::Edge(EdgeKind::Imports),
        "use.ts",
        Language::Typescript,
        1,
    )
}

#[test]
fn zut_a_static_member_of_a_named_class_import_resolves_to_the_member() {
    let mut class = decl(NodeKind::Class, "Foo", "a.ts", 1, true);
    class.qualified_name = "Foo".into();
    let mut method = decl(NodeKind::Method, "make", "a.ts", 2, false);
    method.qualified_name = "Foo::make".into();
    let ctx = project(
        &[
            ("a.ts", "export class Foo {}\n"),
            ("use.ts", "import { Foo } from './a';\nFoo.make();\n"),
        ],
        vec![class, method],
    );
    let found =
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("Foo.make"), &ctx)
            .unwrap();
    assert_eq!(found.target_node_id, "make@a.ts:2");
    assert_eq!(found.confidence, 0.9);
}

#[test]
fn zut_a_member_of_a_namespace_import_is_an_export_of_the_module() {
    let ctx = project(
        &[
            ("util.ts", "export function helper() {}\n"),
            ("use.ts", "import * as util from './util';\n"),
        ],
        vec![decl(NodeKind::Function, "helper", "util.ts", 1, true)],
    );
    let found =
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("util.helper"), &ctx)
            .unwrap();
    assert_eq!(found.target_node_id, "helper@util.ts:1");
}

#[test]
fn zut_a_named_import_binding_resolves_to_the_export_and_a_package_to_nothing() {
    let ctx = project(
        &[
            ("a.ts", "export function f() {}\n"),
            (
                "use.ts",
                "import { f } from './a';\nimport { g } from 'lodash';\n",
            ),
        ],
        vec![decl(NodeKind::Function, "f", "a.ts", 1, true)],
    );
    let resolver = JsImportResolver::new();
    assert!(ImportStrategy::resolve_via_import(&resolver, &imports("f"), &ctx).is_some());
    assert!(ImportStrategy::resolve_via_import(&resolver, &imports("g"), &ctx).is_none());
}

#[test]
fn zut_a_python_file_without_an_import_resolves_nothing() {
    let ctx = project(&[("a.py", "")], vec![]);
    let r = uref(
        "c",
        "x",
        ReferenceKind::Edge(EdgeKind::Calls),
        "a.py",
        Language::Python,
        1,
    );
    assert!(ImportStrategy::resolve_via_import(&JsImportResolver::new(), &r, &ctx).is_none());
}

#[test]
fn zut_an_unreadable_file_resolves_nothing() {
    let ctx = project(&[], vec![]);
    assert!(
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("f"), &ctx).is_none()
    );
}

#[test]
fn zut_admits_a_path_import_a_name_the_file_imports_and_a_member_of_one() {
    let ctx = project(&[("use.ts", "import { f as local } from './a';\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.admits(&imports("./gone"), &ctx));
    assert!(resolver.admits(&calls("local"), &ctx));
    assert!(resolver.admits(&calls("local.member"), &ctx));
    assert!(!resolver.admits(&calls("localish"), &ctx));
    assert!(!resolver.admits(&calls("stranger"), &ctx));
}
