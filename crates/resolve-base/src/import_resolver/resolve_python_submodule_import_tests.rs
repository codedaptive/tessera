//! `resolve_python_submodule_import`: a from-imported name to the submodule file it names.

use super::test_fixture::{project, python_ref};
use super::JsImportResolver;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn zut_python_submodule_import_links_the_submodule_file() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\n"),
            ("pkg/__init__.py", ""),
            ("pkg/certs.py", ""),
        ],
        vec![],
    );
    let found = JsImportResolver::new()
        .resolve_python_submodule_import(&python_ref("main.py", "certs", 1, 0), &ctx);
    assert_eq!(
        found.map(|r| r.target_node_id).as_deref(),
        Some("pkg/certs.py@pkg/certs.py:1")
    );
}

#[test]
fn zut_python_submodule_import_leaves_calls_bare_imports_and_its_own_file() {
    let ctx = project(
        &[
            ("main.py", "from pkg import certs\nimport pkg\n"),
            ("pkg/__init__.py", ""),
            ("pkg/certs.py", "from . import certs\n"),
        ],
        vec![],
    );
    let resolver = JsImportResolver::new();
    let mut call = python_ref("main.py", "certs", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(resolver
        .resolve_python_submodule_import(&call, &ctx)
        .is_none());
    assert!(resolver
        .resolve_python_submodule_import(&python_ref("main.py", "pkg", 2, 0), &ctx)
        .is_none());
    assert!(resolver
        .resolve_python_submodule_import(&python_ref("pkg/certs.py", "certs", 1, 0), &ctx)
        .is_none());
}
