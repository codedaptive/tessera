//! Python module lookup contract, using indexed paths rather than extracted nodes.

use super::build_python_module_index::build_python_module_index;
use super::extensions_for::extensions_for;
use super::python_module_at::python_module_at;
use super::python_module_under::python_module_under;
use super::python_root_heads::python_root_heads;
use super::resolve_python_module::resolve_python_module;
use crate::context::MemoryContext;
use ::shared::Language;

fn index(files: &[&str], configs: &[&str]) -> super::PythonModuleIndex {
    let mut ctx = MemoryContext::default();
    for file in files { ctx.add_file(file, ""); }
    for config in configs { ctx.add_disk_file(config, ""); }
    build_python_module_index(&ctx)
}

#[test]
fn zut_python_extensions() {
    // import-resolver.ts:73
    assert_eq!(extensions_for(Language::Python), &[".py", "/__init__.py"]);
}

#[test]
fn zut_package_beats_module_and_directory_is_not_a_module() {
    // import-resolver.ts:820-824
    let i = index(&["pkg.py", "pkg/__init__.py", "ns/child.py"], &[]);
    assert_eq!(python_module_at("pkg", &i).as_deref(), Some("pkg/__init__.py"));
    assert_eq!(python_module_at("ns", &i), None);
    assert_eq!(python_module_at("ns/child", &i).as_deref(), Some("ns/child.py"));
}

#[test]
fn zut_prefix_requires_package_or_namespace_not_plain_module() {
    // import-resolver.ts:833-842
    let i = index(&["pkg/__init__.py", "pkg/sub.py", "pkg/sub/x.py", "ns/x.py"], &[]);
    assert_eq!(python_module_under("", "pkg/sub/x", &i), None);
    assert_eq!(python_module_under("", "ns/x", &i).as_deref(), Some("ns/x.py"));
    assert_eq!(python_module_under("", "missing/x", &i), None);
}

#[test]
fn zut_heads_classify_concrete_and_namespace_roots() {
    // import-resolver.ts:845-865
    let i = index(&["a/widget/__init__.py", "b/widget/sub.py"], &["a/pyproject.toml", "b/setup.cfg"]);
    let (concrete, namespace) = python_root_heads("widget", &i);
    assert_eq!(concrete, vec!["a".to_string()]);
    assert_eq!(namespace, vec!["b".to_string()]);
    assert_eq!(python_root_heads("missing", &i), (vec![], vec![]));
}

#[test]
fn zut_specifier_shape_and_stdlib_heads() {
    // import-resolver.ts:877,1321-1326
    let i = index(&["pkg/main.py", "pkg/os.py", "os/path.py", "sys.py", "json.py", "re.py", "math.py", "datetime.py", "collections.py", "typing.py", "pathlib.py", "logging.py"], &[]);
    for bad in ["", "a/b", "a-b", "a b"] { assert_eq!(resolve_python_module(bad, "pkg/main.py", &i), None, "{bad}"); }
    // A slash path naming an indexed module (`pkg/main.py`) is still not a dotted module name.
    assert_eq!(resolve_python_module("pkg/main", "pkg/main.py", &i), None);
    for head in ["os", "sys", "json", "re", "math", "datetime", "collections", "typing", "pathlib", "logging"] { assert_eq!(resolve_python_module(head, "pkg/main.py", &i), None, "{head}"); }
    assert_eq!(resolve_python_module(".os", "pkg/main.py", &i).as_deref(), Some("pkg/os.py"));
}

#[test]
fn zut_relative_climb_boundaries_and_from_dot() {
    // import-resolver.ts:883-899
    let i = index(&["pkg/__init__.py", "pkg/sub/__init__.py", "pkg/sub/use.py", "pkg/peer.py", "root.py", "loose/use.py"], &[]);
    assert_eq!(resolve_python_module(".", "pkg/sub/use.py", &i).as_deref(), Some("pkg/sub/__init__.py"));
    assert_eq!(resolve_python_module("..peer", "pkg/sub/use.py", &i).as_deref(), Some("pkg/peer.py"));
    assert_eq!(resolve_python_module("...root", "pkg/sub/use.py", &i), None);
    assert_eq!(resolve_python_module("...root", "loose/use.py", &i), None);
    assert_eq!(resolve_python_module(".", "loose/use.py", &i), None);
}

#[test]
fn zut_nearest_containing_root_and_concrete_head_stop() {
    // import-resolver.ts:906-925
    let i = index(&["thing.py", "svc/thing.py", "svc/use.py", "svc/pkg/__init__.py", "other/pkg/__init__.py", "other/pkg/child.py"], &["svc/pyproject.toml", "other/pyproject.toml"]);
    assert_eq!(resolve_python_module("thing", "svc/use.py", &i).as_deref(), Some("svc/thing.py"));
    assert_eq!(resolve_python_module("pkg.child", "svc/use.py", &i), None);
}

#[test]
fn zut_one_or_multiple_external_concrete_roots() {
    // import-resolver.ts:930-936
    let one = index(&["app/use.py", "a/pkg/__init__.py", "a/pkg/m.py"], &["a/pyproject.toml"]);
    assert_eq!(resolve_python_module("pkg.m", "app/use.py", &one).as_deref(), Some("a/pkg/m.py"));
    let two = index(&["app/use.py", "a/pkg/__init__.py", "a/pkg/m.py", "b/pkg/__init__.py", "b/pkg/m.py"], &["a/pyproject.toml", "b/pyproject.toml"]);
    assert_eq!(resolve_python_module("pkg.m", "app/use.py", &two), None);
}

#[test]
fn zut_namespace_ambiguity() {
    // import-resolver.ts:938-944
    let i = index(&["app/use.py", "a/ns/m.py", "b/ns/m.py"], &["a/pyproject.toml", "b/pyproject.toml"]);
    assert_eq!(resolve_python_module("ns.m", "app/use.py", &i), None);
}

#[test]
fn zut_local_and_non_project_service_reach() {
    // import-resolver.ts:700-724,930-944
    let i = index(&["app/use.py", "tests/use.py", "tests/fixture/pkg/__init__.py", "tests/fixture/pkg/m.py"], &["tests/fixture/pyproject.toml"]);
    assert_eq!(resolve_python_module("pkg.m", "app/use.py", &i), None);
    assert_eq!(resolve_python_module("pkg.m", "tests/use.py", &i).as_deref(), Some("tests/fixture/pkg/m.py"));
}

#[test]
fn zut_package_enclosure_limits_service_reach() {
    // import-resolver.ts:703-707
    let i = index(&["outer/__init__.py", "outer/service/pkg/__init__.py", "outer/service/pkg/m.py", "outer/use.py", "outer/service/use.py"], &["outer/service/pyproject.toml"]);
    assert_eq!(resolve_python_module("pkg.m", "outer/use.py", &i), None);
    assert_eq!(resolve_python_module("pkg.m", "outer/service/use.py", &i).as_deref(), Some("outer/service/pkg/m.py"));
}

#[test]
fn zut_service_that_is_a_package_reaches_only_itself() {
    // import-resolver.ts:698
    let i = index(&["svc/__init__.py", "svc/mod.py", "svc/use.py", "app/use.py"], &["svc/pyproject.toml"]);
    assert_eq!(resolve_python_module("mod", "app/use.py", &i), None);
    assert_eq!(resolve_python_module("mod", "svc/use.py", &i).as_deref(), Some("svc/mod.py"));
}

#[test]
fn zut_src_service_root_and_setup_py() {
    // import-resolver.ts:725-735
    let i = index(&["app/use.py", "service/setup.py", "service/src/pkg/m.py"], &[]);
    assert_eq!(resolve_python_module("pkg.m", "app/use.py", &i).as_deref(), Some("service/src/pkg/m.py"));
}
