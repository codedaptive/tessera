//! FO-6d joins extract's JavaScript extractor to resolve's import strategy, typed-receiver matcher and edge builder.
//! The five outcomes come from workcrews/resolve/ledger/reports/fo-6d-js-typed-receiver-handback.md:22-28 (Orc #11922):
//! three instance-method calls at 0.9, and two calls that remain unresolved rather than binding project namesakes.

use crate::support::e2e::Graph;
use ::shared::{Edge, EdgeKind, NodeKind, ReferenceKind};

fn call_edges_at<'a>(g: &'a Graph, file: &str, line: u32) -> Vec<&'a Edge> {
    g.all_edges()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls && e.line == Some(line))
        .filter(|e| g.nodes().iter().any(|n| n.id == e.source && n.file_path == file))
        .collect()
}

fn assert_instance_method(g: &Graph, file: &str, line: u32, target_file: &str, qualified: &str) {
    let calls = call_edges_at(g, file, line);
    assert_eq!(calls.len(), 1, "one call at {file}:{line}; edges {:?}; failed {:?}", g.edges(), g.failed());
    let edge = calls[0];
    let target = g.nodes().iter().find(|n| n.id == edge.target).expect("call target exists");
    assert_eq!((target.file_path.as_str(), target.qualified_name.as_str(), target.kind),
        (target_file, qualified, NodeKind::Method));
    let metadata = edge.metadata.as_ref().expect("resolved edge metadata");
    assert_eq!(metadata.get("confidence").and_then(|v| v.as_f64()), Some(0.9));
    assert_eq!(metadata.get("resolvedBy").and_then(|v| v.as_str()), Some("instance-method"));
}

fn assert_unresolved_call(g: &Graph, file: &str, line: u32) {
    assert!(call_edges_at(g, file, line).is_empty(), "no call edge at {file}:{line}: {:?}", g.edges());
    let failed: Vec<_> = g.failed().iter().filter(|r| {
        r.file_path == file && r.line == line && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
    }).collect();
    assert_eq!(failed.len(), 1, "the extractor supplied the refused call at {file}:{line}: {:?}", g.failed());
}

#[test]
fn rit_js_typed_receiver_imported_controller_binds_its_instance_method() {
    let g = Graph::index_with_imports(&[
        ("src/app.js", "import { SemanticExpansionController } from './controller.js';\nexport function run(c) {\n    const expansion = new SemanticExpansionController();\n    expansion.intent(c);\n}\n"),
        ("src/controller.js", "export class SemanticExpansionController {\n    intent(c) { return c; }\n}\n"),
    ]);
    assert_instance_method(&g, "src/app.js", 4, "src/controller.js", "SemanticExpansionController::intent");
}

#[test]
fn rit_js_typed_receiver_top_level_cache_keeps_its_distant_declaration() {
    // Two header lines and 2,000 blank lines put clear() at line 2,003, outside every function.
    let source = format!(
        "import {{ BoundedTTLCache }} from './cache.js';\nlet cache = new BoundedTTLCache(32);\n{}cache.clear();\n",
        "\n".repeat(2000)
    );
    let g = Graph::index_with_imports(&[
        ("src/app.js", &source),
        ("src/cache.js", "export class BoundedTTLCache {\n    clear() {}\n}\n"),
    ]);
    assert!(!g.nodes().iter().any(|n| n.file_path == "src/app.js" && matches!(n.kind, NodeKind::Function | NodeKind::Method)));
    assert_instance_method(&g, "src/app.js", 2003, "src/cache.js", "BoundedTTLCache::clear");
}

#[test]
fn rit_js_typed_receiver_function_assignment_with_rooted_import_binds_update() {
    let g = Graph::index_with_imports(&[
        ("src/app.js", "import { OrbitControls } from '/OrbitControls.js';\nexport function run(a, b) {\n    let x;\n    x = new OrbitControls(a, b);\n    x.update();\n}\n"),
        ("OrbitControls.js", "export class OrbitControls {\n    update() {}\n}\n"),
    ]);
    assert_instance_method(&g, "src/app.js", 5, "OrbitControls.js", "OrbitControls::update");
}

#[test]
fn rit_js_typed_receiver_package_logger_does_not_bind_the_project_namesake() {
    let g = Graph::index_with_imports(&[
        ("src/app.js", "import { Logger } from 'pino';\nexport function run() {\n    const x = new Logger();\n    x.info();\n}\n"),
        ("src/logger.js", "export class Logger {\n    info() {}\n}\n"),
    ]);
    assert_eq!(g.named("info"), ["method Logger::info"]);
    assert_unresolved_call(&g, "src/app.js", 4);
}

#[test]
fn rit_js_typed_receiver_builtin_map_missing_get_does_not_bind_another_type() {
    let g = Graph::index_with_imports(&[
        ("src/app.js", "export function run(k) {\n    let m = new Map();\n    m.get(k);\n}\n"),
        ("src/map.js", "export class Map {\n    clear() {}\n}\nexport class Cache {\n    get(k) {}\n}\n"),
    ]);
    assert_eq!(g.named("Map"), ["class Map"]);
    assert_eq!(g.named("get"), ["method Cache::get"]);
    assert_unresolved_call(&g, "src/app.js", 3);
}
