//! `resolve_import_binding`: what one import of the file gives a reference.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project};
use crate::test_support::uref;
use crate::types::ImportMapping;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// A node whose qualified name is given, not derived from its file.
fn qualified(kind: NodeKind, name: &str, path: &str, line: u32, qualified: &str, exported: bool) -> Node {
    let mut n = decl(kind, name, path, line, exported);
    n.qualified_name = qualified.into();
    n
}

fn import(local: &str, exported: &str, source: &str, is_default: bool, is_namespace: bool) -> ImportMapping {
    ImportMapping {
        local_name: local.into(),
        exported_name: exported.into(),
        source: source.into(),
        is_default,
        is_namespace,
        resolved_path: None,
    }
}

/// Fork import-resolver.ts:3404-3510 at 4fdda779: the binding test (:3406), the export the import names (:3425),
/// a member read through a default binding (:3428-3438), a named class import's member (:3448-3456), the module's
/// export of the member (:3488), nothing under a guessed default (:3499), else the binding's target (:3502-3507).
#[test]
fn resolve_import_binding_outcomes() {
    let ctx = project(
        &[
            ("a.ts", "export function f() {}\nexport class Foo {\n  static make() {}\n}\n"),
            ("util.ts", "export function helper() {}\n"),
            ("lib.ts", "export function first() {}\nexport function other() {}\n"),
            (
                "cjs.js",
                "function main() {}\nfunction extra() {}\nmodule.exports = main;\nmodule.exports.extra = extra;\n",
            ),
            ("use.ts", ""),
        ],
        vec![
            decl(NodeKind::Function, "f", "a.ts", 1, true),
            qualified(NodeKind::Class, "Foo", "a.ts", 2, "Foo", true),
            qualified(NodeKind::Method, "make", "a.ts", 3, "Foo::make", false),
            decl(NodeKind::Function, "helper", "util.ts", 1, true),
            decl(NodeKind::Function, "first", "lib.ts", 1, true),
            decl(NodeKind::Function, "other", "lib.ts", 2, true),
            decl(NodeKind::Function, "main", "cjs.js", 1, false),
            decl(NodeKind::Function, "extra", "cjs.js", 2, false),
        ],
    );
    let named = import("f", "f", "./a", false, false);
    let foo = import("Foo", "Foo", "./a", false, false);
    let lib = import("lib", "lib", "./lib", true, false);
    let cjs = import("m", "m", "./cjs.js", true, false);
    // (label, import, reference name, expected target)
    let rows: [(&str, &ImportMapping, &str, Option<&str>); 13] = [
        ("a name the import does not bind", &named, "fx", None),
        ("a module no file holds", &import("g", "g", "./gone", false, false), "g", None),
        ("a named import", &named, "f", Some("f@a.ts:1")),
        ("a name the module does not export", &import("nope", "nope", "./a", false, false), "nope", None),
        ("a namespace member", &import("util", "util", "./util", false, true), "util.helper", Some("helper@util.ts:1")),
        ("a named class import's member", &foo, "Foo.make", Some("make@a.ts:3")),
        ("a member the named class lacks", &foo, "Foo.gone", Some("Foo@a.ts:2")),
        ("a guessed default", &lib, "lib", Some("first@lib.ts:1")),
        ("a guessed default's module exports the member", &lib, "lib.other", Some("other@lib.ts:2")),
        ("a guessed default's module exports no such member", &lib, "lib.missing", None),
        ("a stated CommonJS default", &cjs, "m", Some("main@cjs.js:1")),
        ("a stated default's module exports the member", &cjs, "m.extra", Some("extra@cjs.js:2")),
        ("a stated default's module exports no such member", &cjs, "m.gone", Some("main@cjs.js:1")),
    ];
    let resolver = JsImportResolver::new();
    let mut failures = Vec::new();
    for (label, imp, name, expected) in rows {
        let r = uref("use.ts", name, ReferenceKind::Edge(EdgeKind::Calls), "use.ts", Language::Typescript, 2);
        let got = resolver.resolve_import_binding(imp, &r, &ctx).map(|found| found.target_node_id);
        if got.as_deref() != expected {
            failures.push(format!("{label}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
