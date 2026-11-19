//! `resolve_via_import` and the strategy's `admits`: what the driver asks of the import resolver.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project, python_decl};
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
fn a_static_member_of_a_named_class_import_resolves_to_the_member() {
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
fn a_member_of_a_namespace_import_is_an_export_of_the_module() {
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
fn a_named_import_binding_resolves_to_the_export_and_a_package_to_nothing() {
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
fn a_python_file_without_an_import_resolves_nothing() {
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

fn python_call(file: &str, name: &str, line: u32) -> crate::types::UnresolvedRef {
    uref(
        "caller",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        file,
        Language::Python,
        line,
    )
}

fn assert_python_target(
    ctx: &crate::context::MemoryContext,
    r: &crate::types::UnresolvedRef,
    id: &str,
) {
    let found = JsImportResolver::new().resolve_via_import(r, ctx);
    assert_eq!(
        found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((id.to_string(), 0.9, crate::types::ResolvedBy::Import))
    );
}

#[test]
fn zut_python_chase_calls_and_imports_follow_package_reexport() {
    let ctx = project(
        &[
            (
                "main.py",
                "from pkg import foo\n\n\ndef run():\n    foo()\n",
            ),
            ("pkg/__init__.py", "from .impl import foo\n"),
            ("pkg/impl.py", "def foo():\n    return 1\n"),
            ("other/thing.py", "def foo(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "foo", "pkg/impl.py", 1, "foo"),
            python_decl(NodeKind::Function, "foo", "other/thing.py", 1, "foo"),
        ],
    );
    for r in [
        python_call("main.py", "foo", 5),
        super::test_fixture::python_ref("main.py", "foo", 1, 0),
        super::test_fixture::python_ref("pkg/__init__.py", "foo", 1, 0),
    ] {
        assert_python_target(&ctx, &r, "foo@pkg/impl.py:1");
    }
}

#[test]
fn zut_python_chase_package_reexport_preserves_alias() {
    let ctx = project(
        &[
            ("main.py", "from pkg import renamed\nrenamed()\n"),
            ("pkg/__init__.py", "from .impl import bar as renamed\n"),
            ("pkg/impl.py", "def bar(): pass\n"),
            ("other/thing.py", "def bar(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "bar", "pkg/impl.py", 1, "bar"),
            python_decl(NodeKind::Function, "bar", "other/thing.py", 1, "bar"),
        ],
    );
    assert_python_target(
        &ctx,
        &python_call("main.py", "renamed", 2),
        "bar@pkg/impl.py:1",
    );
}

#[test]
fn zut_python_chase_star_reexport_respects_explicit_all() {
    let ctx = project(
        &[
            (
                "main.py",
                "from pkg import shown, hidden\nshown()\nhidden()\n",
            ),
            ("pkg/__init__.py", "from .more import *\n"),
            (
                "pkg/more.py",
                "__all__ = [\"shown\"]\ndef shown(): pass\ndef hidden(): pass\n",
            ),
        ],
        vec![
            python_decl(NodeKind::Function, "shown", "pkg/more.py", 2, "shown"),
            python_decl(NodeKind::Function, "hidden", "pkg/more.py", 3, "hidden"),
        ],
    );
    assert_python_target(
        &ctx,
        &python_call("main.py", "shown", 2),
        "shown@pkg/more.py:2",
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "hidden", 3), &ctx)
        .is_none());
}

#[test]
fn zut_python_chase_star_reexport_without_all_excludes_private_names() {
    let ctx = project(
        &[
            (
                "main.py",
                "from pkg import hidden, _private\nhidden()\n_private()\n",
            ),
            ("pkg/__init__.py", "from .more import *\n"),
            ("pkg/more.py", "def hidden(): pass\ndef _private(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "hidden", "pkg/more.py", 1, "hidden"),
            python_decl(NodeKind::Function, "_private", "pkg/more.py", 2, "_private"),
        ],
    );
    assert_python_target(
        &ctx,
        &python_call("main.py", "hidden", 2),
        "hidden@pkg/more.py:1",
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "_private", 3), &ctx)
        .is_none());
}

#[test]
fn zut_python_chase_barrel_comments_and_docstrings_do_not_reexport() {
    let ctx = project(
        &[
            ("main.py", "from pkg import phantom\nphantom()\n"),
            (
                "pkg/__init__.py",
                "# from .ghost import phantom\n\"\"\"\nfrom .ghost import phantom\n\"\"\"\n",
            ),
            ("pkg/ghost.py", "def phantom(): pass\n"),
        ],
        vec![python_decl(
            NodeKind::Function,
            "phantom",
            "pkg/ghost.py",
            1,
            "phantom",
        )],
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "phantom", 2), &ctx)
        .is_none());
}

#[test]
fn zut_python_chase_submodules_and_package_bound_names_resolve_distinctly() {
    let ctx = project(
        &[
            (
                "main.py",
                "import lib\nfrom pkg import certs, helper\nfrom lib import tool as t\n",
            ),
            (
                "pkg/__init__.py",
                "from . import certs\nfrom .bound import helper\n",
            ),
            ("pkg/certs.py", ""),
            ("pkg/bound.py", "def helper(): pass\n"),
            ("pkg/helper.py", "def helper(): pass\n"),
            ("lib/__init__.py", ""),
            ("lib/tool.py", ""),
        ],
        vec![
            python_decl(NodeKind::Function, "helper", "pkg/bound.py", 1, "helper"),
            python_decl(NodeKind::Function, "helper", "pkg/helper.py", 1, "helper"),
        ],
    );
    for (name, line, target) in [
        ("certs", 2, "pkg/certs.py@pkg/certs.py:1"),
        ("helper", 2, "helper@pkg/bound.py:1"),
        ("t", 3, "lib/tool.py@lib/tool.py:1"),
    ] {
        assert_python_target(
            &ctx,
            &super::test_fixture::python_ref("main.py", name, line, 0),
            target,
        );
    }
}

#[test]
fn zut_python_chase_bare_package_import_does_not_bind() {
    let ctx = project(
        &[
            ("main.py", "import queuekit\n"),
            ("queuekit/__init__.py", ""),
        ],
        vec![],
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(
            &super::test_fixture::python_ref("main.py", "queuekit", 1, 0),
            &ctx
        )
        .is_none());
}

#[test]
#[ignore = "fork 4fdda779 links it (fixture case5); promoted RIT rit_python_bare_and_stdlib_imports_do_not_bind_project_files pins no edge; awaiting Orc's ruling"]
fn zut_correct_fork_links_a_bare_package_import_to_its_init() {
    let ctx = project(
        &[
            ("main.py", "import queuekit\n"),
            ("queuekit/__init__.py", ""),
        ],
        vec![],
    );
    assert_python_target(
        &ctx,
        &super::test_fixture::python_ref("main.py", "queuekit", 1, 0),
        "queuekit/__init__.py@queuekit/__init__.py:1",
    );
}

#[test]
fn zut_python_chase_dotted_call_is_not_chased() {
    let ctx = project(
        &[
            ("main.py", "import pkg\npkg.foo()\n"),
            ("pkg/__init__.py", "def foo(): pass\n"),
        ],
        vec![python_decl(
            NodeKind::Function,
            "foo",
            "pkg/__init__.py",
            1,
            "foo",
        )],
    );
    assert!(JsImportResolver::new()
        .resolve_via_import(&python_call("main.py", "pkg.foo", 2), &ctx)
        .is_none());
}

#[test]
fn an_unreadable_file_resolves_nothing() {
    let ctx = project(&[], vec![]);
    assert!(
        ImportStrategy::resolve_via_import(&JsImportResolver::new(), &calls("f"), &ctx).is_none()
    );
}

#[test]
fn admits_a_path_import_a_name_the_file_imports_and_a_member_of_one() {
    let ctx = project(&[("use.ts", "import { f as local } from './a';\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.admits(&imports("./gone"), &ctx));
    assert!(resolver.admits(&calls("local"), &ctx));
    assert!(resolver.admits(&calls("local.member"), &ctx));
    assert!(!resolver.admits(&calls("localish"), &ctx));
    assert!(!resolver.admits(&calls("stranger"), &ctx));
}
