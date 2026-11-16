//! Python module references at the import resolver boundary.

use super::is_python_from_import_module::is_python_from_import_module;
use super::test_fixture::project;
use super::JsImportResolver;
use crate::test_support::uref;
use crate::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, ReferenceKind};

fn reference(file: &str, name: &str, line: u32, column: u32) -> UnresolvedRef {
    let mut r = uref("source", name, ReferenceKind::Edge(EdgeKind::Imports), file, Language::Python, line);
    r.column = column;
    r
}

#[test]
fn zut_from_import_detection_and_continuation() {
    // name-matcher.ts:26035-26049; columns are UTF-16, lines are 1-based.
    let ctx = project(&[("a.py", "from pkg import X\nfrom pkg \\\n  import Y\nimport pkg\nif x == \"é\": from pkg import Z\nfrom pkg_extra import Z\n")], vec![]);
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 1, 0), &ctx));
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 2, 0), &ctx));
    assert!(!is_python_from_import_module(&reference("a.py", "pkg", 4, 0), &ctx));
    assert!(is_python_from_import_module(&reference("a.py", "pkg", 5, 13), &ctx));
    assert!(!is_python_from_import_module(&reference("a.py", "pkg", 6, 0), &ctx));
    let mut call = reference("a.py", "pkg", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(!is_python_from_import_module(&call, &ctx));
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
    call.language = Language::Typescript;
    assert!(!is_python_from_import_module(&call, &ctx));
}

#[test]
fn zut_python_module_import_requires_eligible_ref_and_distinct_file_node() {
    // import-resolver.ts:1160-1164,3971-3985
    let ctx = project(&[("pkg/__init__.py", "from . import X\n"), ("pkg/m.py", ""), ("use.py", "import pkg\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.resolve_python_module_import(&reference("pkg/__init__.py", ".", 1, 0), &ctx).is_none());
    assert!(resolver.resolve_python_module_import(&reference("use.py", "pkg", 1, 0), &ctx).is_none());
    let mut call = reference("pkg/__init__.py", ".m", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(resolver.resolve_python_module_import(&call, &ctx).is_none());
    let found = resolver.resolve_python_module_import(&reference("pkg/__init__.py", ".m", 1, 0), &ctx).unwrap();
    assert_eq!(found.target_node_id, "pkg/m.py@pkg/m.py:1");
    assert_eq!(found.confidence, 0.9);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

mod integration {
    use super::*;

    #[test]
    fn zit_c8_twelve_module_imports_target_file_nodes() {
        // import-resolver.ts:3971-3985; name-matcher.ts:26035-26049.
        let q = "packages/kits/QueueKit/python";
        let m = "apps/moot-memory-adapter";
        let files = [
            ("packages/kits/QueueKit/python/queuekit/__init__.py", "from .job import (\nfrom .filesystem_backend import X\nfrom .queue import X\n"),
            ("packages/kits/QueueKit/python/queuekit/job.py", ""),
            ("packages/kits/QueueKit/python/queuekit/queue.py", "from .job import X\n"),
            ("packages/kits/QueueKit/python/queuekit/filesystem_backend.py", "from .job import X\nfrom .queue import X\n"),
            ("packages/kits/QueueKit/python/tests/test_conformance.py", "from queuekit.job import (\n"),
            ("packages/kits/QueueKit/python/tests/test_filesystem_backend.py", "from queuekit import (\nfrom queuekit.filesystem_backend import X\n"),
            ("apps/moot-memory-adapter/moot_memory/__init__.py", "from .moot_memory import X\nfrom .moot_memory import Y\n"),
            ("apps/moot-memory-adapter/moot_memory/moot_memory.py", ""),
            ("apps/moot-memory-adapter/tests/test_memory_adapter.py", "from moot_memory import MootMemoryHandler\n"),
        ];
        let mut ctx = project(&files, vec![]);
        ctx.add_disk_file(&format!("{q}/pyproject.toml"), "");
        ctx.add_disk_file(&format!("{m}/pyproject.toml"), "");
        let cases = [
            ("packages/kits/QueueKit/python/queuekit/__init__.py", ".job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
            ("packages/kits/QueueKit/python/queuekit/__init__.py", ".filesystem_backend", 2, "packages/kits/QueueKit/python/queuekit/filesystem_backend.py"),
            ("packages/kits/QueueKit/python/queuekit/__init__.py", ".queue", 3, "packages/kits/QueueKit/python/queuekit/queue.py"),
            ("packages/kits/QueueKit/python/queuekit/queue.py", ".job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
            ("packages/kits/QueueKit/python/queuekit/filesystem_backend.py", ".job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
            ("packages/kits/QueueKit/python/queuekit/filesystem_backend.py", ".queue", 2, "packages/kits/QueueKit/python/queuekit/queue.py"),
            ("packages/kits/QueueKit/python/tests/test_conformance.py", "queuekit.job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
            ("packages/kits/QueueKit/python/tests/test_filesystem_backend.py", "queuekit", 1, "packages/kits/QueueKit/python/queuekit/__init__.py"),
            ("packages/kits/QueueKit/python/tests/test_filesystem_backend.py", "queuekit.filesystem_backend", 2, "packages/kits/QueueKit/python/queuekit/filesystem_backend.py"),
            ("apps/moot-memory-adapter/moot_memory/__init__.py", ".moot_memory", 1, "apps/moot-memory-adapter/moot_memory/moot_memory.py"),
            ("apps/moot-memory-adapter/moot_memory/__init__.py", ".moot_memory", 2, "apps/moot-memory-adapter/moot_memory/moot_memory.py"),
            ("apps/moot-memory-adapter/tests/test_memory_adapter.py", "moot_memory", 1, "apps/moot-memory-adapter/moot_memory/__init__.py"),
        ];
        let resolver = JsImportResolver::new();
        for (file, name, line, target) in cases {
            let found = resolver.resolve_via_import(&reference(file, name, line, 0), &ctx).unwrap_or_else(|| panic!("{file}:{line} {name}"));
            assert_eq!(found.target_node_id, format!("{target}@{target}:1"));
            assert_eq!(found.confidence, 0.9);
            assert_eq!(found.resolved_by, ResolvedBy::Import);
        }
    }

    #[test]
    fn zit_bare_import_calls_and_stdlib_do_not_resolve() {
        // import-resolver.ts:1321-1326,3971-3985
        let ctx = project(&[("pkg/__init__.py", ""), ("os/path.py", ""), ("use.py", "import pkg\nfrom os.path import join\n")], vec![]);
        let resolver = JsImportResolver::new();
        assert!(resolver.resolve_via_import(&reference("use.py", "pkg", 1, 0), &ctx).is_none());
        assert!(resolver.resolve_via_import(&reference("use.py", "os.path", 2, 0), &ctx).is_none());
        let mut call = reference("use.py", "pkg.x", 1, 0);
        call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
        assert!(resolver.resolve_via_import(&call, &ctx).is_none());
    }
}
