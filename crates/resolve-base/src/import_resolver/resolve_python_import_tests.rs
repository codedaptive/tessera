//! `resolve_python_import`, through `resolve_via_import`: Python references chased through their file's imports.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{project, python_decl};
use crate::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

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
fn zut_python_chase_default_renamed_takes_the_default_guess_as_the_fork_does() {
    let ctx = project(
        &[
            ("main.py", "from pkg import renamed\nrenamed()\n"),
            ("pkg/__init__.py", "from .impl import default as renamed\n"),
            ("pkg/impl.py", "def first():\n    return 1\n\n\ndef default():\n    return 2\n"),
            ("other/thing.py", "def default(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "first", "pkg/impl.py", 1, "first"),
            python_decl(NodeKind::Function, "default", "pkg/impl.py", 5, "default"),
            python_decl(NodeKind::Function, "default", "other/thing.py", 1, "default"),
        ],
    );
    assert_python_target(&ctx, &python_call("main.py", "renamed", 2), "first@pkg/impl.py:1");
}

#[test]
#[ignore = "fork-faithful, disputed (Kong agent-ada29ce4be6758aac#8): fork 4fdda779 import-resolver.ts:4382 gives first (fixture case10); correct answer pinned under R-5 + S-7 item 3"]
fn zut_correct_python_default_renamed_reaches_the_def_named_default() {
    let ctx = project(
        &[
            ("main.py", "from pkg import renamed\nrenamed()\n"),
            ("pkg/__init__.py", "from .impl import default as renamed\n"),
            ("pkg/impl.py", "def first():\n    return 1\n\n\ndef default():\n    return 2\n"),
            ("other/thing.py", "def default(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "first", "pkg/impl.py", 1, "first"),
            python_decl(NodeKind::Function, "default", "pkg/impl.py", 5, "default"),
            python_decl(NodeKind::Function, "default", "other/thing.py", 1, "default"),
        ],
    );
    assert_python_target(&ctx, &python_call("main.py", "renamed", 2), "default@pkg/impl.py:5");
}

#[test]
fn zut_python_chase_submodule_renamed_by_the_package_takes_the_namesake_as_the_fork_does() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\n"),
            ("pkg/__init__.py", "from . import real as certs\n"),
            ("pkg/real.py", "def where(): pass\n"),
            ("pkg/certs.py", "def where(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "where", "pkg/real.py", 1, "where"),
            python_decl(NodeKind::Function, "where", "pkg/certs.py", 1, "where"),
        ],
    );
    assert_python_target(
        &ctx,
        &super::test_fixture::python_ref("main.py", "certs", 1, 0),
        "pkg/certs.py@pkg/certs.py:1",
    );
}

#[test]
#[ignore = "fork-faithful, disputed (Kong agent-ada29ce4be6758aac#9): fork 4fdda779 import-resolver.ts:3814-3827 gives pkg/certs.py (fixture case11); correct answer pinned under R-5 + S-7 item 3"]
fn zut_correct_python_submodule_renamed_by_the_package_reaches_it() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\n"),
            ("pkg/__init__.py", "from . import real as certs\n"),
            ("pkg/real.py", "def where(): pass\n"),
            ("pkg/certs.py", "def where(): pass\n"),
        ],
        vec![
            python_decl(NodeKind::Function, "where", "pkg/real.py", 1, "where"),
            python_decl(NodeKind::Function, "where", "pkg/certs.py", 1, "where"),
        ],
    );
    assert_python_target(
        &ctx,
        &super::test_fixture::python_ref("main.py", "certs", 1, 0),
        "pkg/real.py@pkg/real.py:1",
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
#[ignore = "S-204: the fork's answer (fixture case5); un-ignored by S-204's follow-on order resolve-python-bare-import, which ports the bare-import link and flips the promoted RIT's queuekit half"]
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
