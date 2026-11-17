//! Which declarations another file can name (fork `isVisibleAcrossFiles`, its all-language, Objective-C and
//! `PRIVATE_IS_FILE_LOCAL` clauses).

use super::is_visible_across_files::is_visible_across_files;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

fn decl(kind: NodeKind, name: &str, file: &str, language: Language) -> Node {
    node(name, kind, name, name, file, language, 1)
}

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 3)
}

#[test]
fn zut_go_route_package_gate_rejects_unexported_function_in_another_directory() {
    // Fork name-matcher.ts:4141.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux_test.go", "package chi\nfunc testHandler() {}\n");
    ctx.add_file("middleware/value_test.go", "package middleware\nfunc use() { testHandler() }\n");
    let target = decl(NodeKind::Function, "testHandler", "mux_test.go", Language::Go);
    assert!(!is_visible_across_files(
        &target, &call("testHandler", "middleware/value_test.go", Language::Go), &ctx
    ));
}

mod integration {
    use super::*;
    use crate::driver::ReferenceResolver;

    #[test]
    fn zit_go_route_package_gate_resolver_rejects_unexported_but_keeps_exported() {
        // Fork name-matcher.ts:4141, reached through the resolver.
        let mut ctx = MemoryContext::default();
        ctx.add_file("mux_test.go", "package chi\nfunc testHandler() {}\nfunc TestHandler() {}\n");
        ctx.add_file("middleware/value_test.go", "package middleware\nfunc use() { testHandler(); TestHandler() }\n");
        ctx.add_node(decl(NodeKind::Function, "testHandler", "mux_test.go", Language::Go));
        ctx.add_node(decl(NodeKind::Function, "TestHandler", "mux_test.go", Language::Go));
        ctx.add_node(decl(NodeKind::Function, "caller", "middleware/value_test.go", Language::Go));
        let resolver = ReferenceResolver::new(&ctx);
        let mut lower = call("testHandler", "middleware/value_test.go", Language::Go);
        lower.line = 2;
        lower.column = 13;
        let mut upper = call("TestHandler", "middleware/value_test.go", Language::Go);
        upper.line = 2;
        upper.column = 28;
        assert_eq!(resolver.resolve_one(&lower).map(|r| r.target_node_id), None);
        assert_eq!(resolver.resolve_one(&upper).map(|r| r.target_node_id).as_deref(), Some("TestHandler"));
    }
}

fn private(mut n: Node) -> Node {
    n.visibility = Some(Visibility::Private);
    n
}

#[test]
fn a_private_swift_declaration_only_from_its_own_file() {
    let ctx = MemoryContext::default();
    let f = private(decl(
        NodeKind::Function,
        "reset",
        "App/Store.swift",
        Language::Swift,
    ));
    assert!(!is_visible_across_files(
        &f,
        &call("reset", "App/View.swift", Language::Swift),
        &ctx
    ));
    assert!(is_visible_across_files(
        &f,
        &call("reset", "App/Store.swift", Language::Swift),
        &ctx
    ));
    let open = decl(
        NodeKind::Function,
        "reset",
        "App/Store.swift",
        Language::Swift,
    );
    assert!(is_visible_across_files(
        &open,
        &call("reset", "App/View.swift", Language::Swift),
        &ctx
    ));
}

#[test]
fn private_is_file_local_in_every_language_of_the_forks_set_only() {
    let ctx = MemoryContext::default();
    for (language, file) in [
        (Language::Kotlin, "a/Prefs.kt"),
        (Language::Java, "a/Prefs.java"),
        (Language::Csharp, "a/Prefs.cs"),
        (Language::Scala, "a/Prefs.scala"),
        (Language::Php, "a/Prefs.php"),
    ] {
        let m = private(decl(NodeKind::Method, "apply", file, language));
        assert!(
            !is_visible_across_files(&m, &call("apply", "b/Use.x", language), &ctx),
            "{language:?}"
        );
    }
    // A TypeScript `private` member is no file-local declaration (its ES-module rules are resolve-js-ts's).
    let ts = private(decl(
        NodeKind::Method,
        "apply",
        "a/prefs.ts",
        Language::Typescript,
    ));
    assert!(is_visible_across_files(
        &ts,
        &call("apply", "b/use.ts", Language::Typescript),
        &ctx
    ));
}

#[test]
fn a_test_suites_declaration_only_from_test_code() {
    let ctx = MemoryContext::default();
    let record = decl(
        NodeKind::Class,
        "Record",
        "test/functional/entity/Record.ts",
        Language::Typescript,
    );
    assert!(!is_visible_across_files(
        &record,
        &call("Record", "src/columns.ts", Language::Typescript),
        &ctx
    ));
    assert!(is_visible_across_files(
        &record,
        &call(
            "Record",
            "test/functional/record.test.ts",
            Language::Typescript
        ),
        &ctx
    ));
    let stub = decl(
        NodeKind::Function,
        "stubConnection",
        "src/testing/stub.ts",
        Language::Typescript,
    );
    assert!(is_visible_across_files(
        &stub,
        &call("stubConnection", "src/columns.ts", Language::Typescript),
        &ctx
    ));
}

#[test]
fn a_minified_scripts_declaration_only_from_its_own_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("static/js/vendor.min.js", "function $(e){return e}\n");
    let dollar = decl(
        NodeKind::Function,
        "$",
        "static/js/vendor.min.js",
        Language::Javascript,
    );
    assert!(!is_visible_across_files(
        &dollar,
        &call("$", "static/js/app.js", Language::Javascript),
        &ctx
    ));
    assert!(is_visible_across_files(
        &dollar,
        &call("$", "static/js/vendor.min.js", Language::Javascript),
        &ctx
    ));
}

#[test]
fn an_objc_source_files_own_globals_and_c_types_stay_its_own() {
    let ctx = MemoryContext::default();
    let lock = decl(
        NodeKind::Struct,
        "Lock",
        "runtime/synchronized.m",
        Language::Objc,
    );
    assert!(!is_visible_across_files(
        &lock,
        &call("Lock", "runtime/amiga.m", Language::Objc),
        &ctx
    ));
    let header = decl(
        NodeKind::Variable,
        "OFStdOut",
        "src/OFStdIOStream.h",
        Language::Objc,
    );
    assert!(is_visible_across_files(
        &header,
        &call("OFStdOut", "src/main.m", Language::Objc),
        &ctx
    ));
    let class = decl(
        NodeKind::Class,
        "OFLock",
        "runtime/synchronized.m",
        Language::Objc,
    );
    assert!(is_visible_across_files(
        &class,
        &call("OFLock", "runtime/amiga.m", Language::Objc),
        &ctx
    ));
}
