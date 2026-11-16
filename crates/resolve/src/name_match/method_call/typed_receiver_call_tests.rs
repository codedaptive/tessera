//! A call on a receiver its declaration types.

use super::typed_receiver_call::typed_receiver_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::swift::type_visibility::SwiftMemo;
use crate::test_support::rust_project;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::test_support::node;
use ::shared::NodeKind;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

const DEFS: &str = "final class Store {
    func contains(_ id: Int) -> Bool { false }
}
final class Bag {
    func contains(_ id: Int) -> Bool { true }
}
class Motor {
    func start() {}
}
";

const USE: &str = "final class Screen {
    var store: Store!
    var count: Int = 0
    func a(_ b: Bag) -> Bool { b.contains(1) }
    func c() -> Bool { store.contains(1) }
    func d() { let x = JSONDecoder(); x.decode() }
    func e(_ b: Bag) { b.missing() }
    func f<E: Motor, F>(_ e: E, _ f: F) { e.start(); f.go() }
    func g() { unknown.contains(1) }
}
";

fn project() -> MemoryContext {
    swift_project(&[
        ("Sources/App/Defs.swift", DEFS),
        ("Sources/App/Use.swift", USE),
    ])
}

fn typed(ctx: &MemoryContext, receiver: &str, method: &str, line: u32) -> Option<Option<String>> {
    let r = uref(
        "c",
        &format!("{receiver}.{method}"),
        EdgeKind::Calls.into(),
        "Sources/App/Use.swift",
        Language::Swift,
        line,
    );
    typed_receiver_call(receiver, method, &r, ctx, &SwiftMemo::default(), None).map(|answer| {
        answer.map(|m| {
            assert_eq!(
                (m.confidence, m.resolved_by),
                (0.9, ResolvedBy::InstanceMethod)
            );
            ctx.get_node_by_id(&m.target_node_id)
                .expect("node")
                .qualified_name
        })
    })
}

#[test]
fn a_parameter_or_a_property_types_the_call() {
    let ctx = project();
    assert_eq!(
        typed(&ctx, "b", "contains", 4),
        Some(Some("Bag::contains".into()))
    );
    assert_eq!(
        typed(&ctx, "store", "contains", 5),
        Some(Some("Store::contains".into()))
    );
}

#[test]
fn an_outside_type_or_a_built_in_member_or_an_unbounded_parameter_is_no_edge() {
    let ctx = project();
    assert_eq!(typed(&ctx, "x", "decode", 6), Some(None));
    assert_eq!(typed(&ctx, "f", "go", 8), Some(None));
}

#[test]
fn a_bounded_parameter_reads_its_bound() {
    let ctx = project();
    assert_eq!(
        typed(&ctx, "e", "start", 8),
        Some(Some("Motor::start".into()))
    );
}

#[test]
fn a_project_type_without_the_method_or_an_untyped_receiver_leaves_it_open() {
    let ctx = project();
    assert_eq!(typed(&ctx, "b", "missing", 7), None);
    assert_eq!(typed(&ctx, "unknown", "contains", 9), None);
}

#[test]
fn u3_rust_a_local_built_by_a_constructor_reaches_its_types_method() {
    // fork name-matcher.ts:20264: `let heap= TopKHeap::new()` (no space before `=`) types `heap.len()` as `TopKHeap::len`.
    let src = "pub struct TopKHeap;\nimpl TopKHeap {\n    pub fn new() -> Self { TopKHeap }\n    pub fn len(&self) -> usize { 0 }\n}\npub fn built() -> usize {\n    let heap= TopKHeap::new();\n    heap.len()\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let r = uref(
        "caller",
        "heap.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        8,
    );
    let answer = typed_receiver_call("heap", "len", &r, &ctx, &SwiftMemo::default(), None);
    let target = answer
        .flatten()
        .and_then(|m| ctx.get_node_by_id(&m.target_node_id))
        .map(|n| n.qualified_name);
    assert_eq!(target, Some("TopKHeap::len".to_string()));
}

fn js_typed(source: &str, method: &str, nodes: Vec<::shared::Node>) -> Option<Option<(String, f64, ResolvedBy)>> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", source);
    for n in nodes { ctx.add_node(n); }
    let r = uref("caller", &format!("x.{method}"), EdgeKind::Calls.into(), "use.ts", Language::Typescript, 2);
    typed_receiver_call("x", method, &r, &ctx, &SwiftMemo::default(), None)
        .map(|answer| answer.map(|m| (m.target_node_id, m.confidence, m.resolved_by)))
}

// Fork name-matcher.ts:24834: the declared receiver's method is an instance edge at 0.9.
#[test]
fn zut_js_typed_receiver_resolves_the_declared_type_method() {
    let member = node("intent", NodeKind::Method, "intent", "SemanticExpansionController::intent", "defs.js", Language::Javascript, 2);
    assert_eq!(js_typed("const x = new SemanticExpansionController();\nx.intent();", "intent", vec![member]),
        Some(Some(("intent".into(), 0.9, ResolvedBy::InstanceMethod))));
}

// Fork name-matcher.ts:24868-24873 and js-builtins.ts:2-8: builtin types stop fallback even if declared locally.
#[test]
fn zut_js_builtin_type_without_method_is_authoritative() {
    let class = node("array", NodeKind::Class, "Array", "Array", "defs.ts", Language::Typescript, 1);
    assert_eq!(js_typed("let x: Array;\nx.missing();", "missing", vec![class]), Some(None));
}

// Fork name-matcher.ts:24868-24873 and js-builtins.ts:70-73: primitive types stop fallback.
#[test]
fn zut_js_primitive_type_without_method_is_authoritative() {
    let class = node("text", NodeKind::Class, "string", "string", "defs.ts", Language::Typescript, 1);
    assert_eq!(js_typed("const x = new string();\nx.missing();", "missing", vec![class]), Some(None));
}

// Fork name-matcher.ts:24896: an undeclared capitalized type is an authoritative no-target.
#[test]
fn zut_js_undeclared_capitalized_type_is_authoritative() {
    assert_eq!(js_typed("let x: ExternalService;\nx.missing();", "missing", vec![]), Some(None));
}

// Fork name-matcher.ts:24736-24749,24834: the port treats a bracketed type as no evidence (the fork reads it as its
// element or indexed type), and a declared type without the method stays open.
#[test]
fn zut_js_array_and_declared_missing_type_leave_fallback_open() {
    let member = node("go", NodeKind::Method, "go", "Item::go", "defs.ts", Language::Typescript, 2);
    let class = node("item", NodeKind::Class, "Item", "Item", "defs.ts", Language::Typescript, 1);
    assert_eq!(js_typed("let x: Item;\nx.go();", "go", vec![member.clone()]), Some(Some(("go".into(), 0.9, ResolvedBy::InstanceMethod))));
    assert_eq!(js_typed("let x: Item[];\nx.go();", "go", vec![member]), None);
    assert_eq!(js_typed("let x: Item;\nx.missing();", "missing", vec![class]), None);
}

fn js_imported(import: &str) -> Option<Option<(String, f64, ResolvedBy)>> {
    let member = node("info", NodeKind::Method, "info", "Logger::info", "logger.ts", Language::Typescript, 2);
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", &format!("import {{ Logger }} from '{import}';\nconst x = new Logger();\nx.info();"));
    ctx.add_node(member);
    let r = uref("caller", "x.info", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 3);
    typed_receiver_call("x", "info", &r, &ctx, &SwiftMemo::default(), None)
        .map(|answer| answer.map(|m| (m.target_node_id, m.confidence, m.resolved_by)))
}

// Fork name-matcher.ts:24793-24817 (tsOutsideTypeDeclaration :30952): a type imported from a package is not the
// project's namesake, so the typed step gives no evidence.
#[test]
fn zut_js_type_imported_from_a_package_is_no_evidence() {
    assert_eq!(js_imported("pino"), None);
}

// Fork name-matcher.ts:24793-24817 (tsImportedTypeFile :21300): a relative or rooted import is a project file.
#[test]
fn zut_js_type_imported_from_a_project_path_is_typed() {
    for import in ["./logger", "/OrbitControls.js"] {
        assert_eq!(js_imported(import), Some(Some(("info".into(), 0.9, ResolvedBy::InstanceMethod))), "{import}");
    }
}
