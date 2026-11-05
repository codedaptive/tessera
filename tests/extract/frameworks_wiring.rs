//! `extract_from_source` through the public surface: the fork's `extractFromSource` (tree-sitter.ts 9718-9837,
//! f2b04c92) runs the language route, then the named frameworks' extractors in registry order, appending their nodes
//! and references. Vapor's routes are the fork's `vaporResolver.extract` (resolution/frameworks/swift.ts): `use:`
//! routes, then `on(.METHOD, …)` routes, then trailing-closure routes, each reference at the route's line, column 0.

use std::sync::Arc;

use tessera::extract::{extract_file, extract_from_source, extract_markup_file, KernelError};
use tessera::resolve::context::ResolutionContext;
use tessera::resolve::frameworks::{FrameworkExtractionResult, FrameworkRegistry, FrameworkResolver};
use tessera::resolve::rust::RustMemo;
use tessera::resolve::types::{ResolvedRef, UnresolvedRef};
use tessera::shared::{
    EdgeKind, ExtractionResult, Language, Node, NodeKind, ReferenceKind, UnresolvedReference,
};

const FILE: &str = "Sources/App/routes.swift";

/// A `use:` route with a typed receiver (line 5), an `on` route (line 6) and a closure route (line 7).
const ROUTES: &str = "import Vapor\n\nfunc routes(_ app: Application) throws {\n    let todos = TodoController()\n    app.get(\"todos\", use: todos.index)\n    app.on(.POST, \"todos\", use: create)\n    app.get(\"hello\") { req in\n        greet(req)\n    }\n}\n";

/// A universal framework adding one node and one reference per file.
struct Fake(&'static str);

impl FrameworkResolver for Fake {
    fn name(&self) -> &str {
        self.0
    }
    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(true)
    }
    fn resolve(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        None
    }
    fn extract(&self, file: &str, _content: &str) -> FrameworkExtractionResult {
        let mut node = route(&format!("{}:{file}", self.0), 1, &format!("{} route", self.0));
        node.file_path = file.to_string();
        let reference = UnresolvedRef {
            from_node_id: node.id.clone(),
            reference_name: format!("{}Target", self.0),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1,
            column: 0,
            file_path: file.to_string(),
            language: Language::Swift,
            candidates: None,
            row_id: None,
            name_tail: None,
        };
        FrameworkExtractionResult { nodes: vec![node], references: vec![reference], ..Default::default() }
    }
}

fn route(id: &str, line: u32, name: &str) -> Node {
    Node {
        id: id.to_string(),
        kind: NodeKind::Route,
        name: name.to_string(),
        qualified_name: String::new(),
        file_path: FILE.to_string(),
        language: Language::Swift,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

type NodeKey = (String, NodeKind, String, u32, u32);

fn keys(nodes: &[Node]) -> Vec<NodeKey> {
    nodes.iter().map(|n| (n.id.clone(), n.kind, n.name.clone(), n.start_line, n.end_line)).collect()
}

fn reference(from: &str, name: &str, kind: EdgeKind, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.to_string(),
        reference_name: name.to_string(),
        reference_kind: ReferenceKind::Edge(kind),
        line,
        column: 0,
        file_path: Some(FILE.to_string()),
        language: Some(Language::Swift),
        candidates: None,
        row_id: None,
    }
}

const GET_TODOS: &str = "route:Sources/App/routes.swift:5:GET:/todos";
const POST_TODOS: &str = "route:Sources/App/routes.swift:6:POST:/todos";
const GET_HELLO: &str = "route:Sources/App/routes.swift:7:GET:/hello";

/// Vapor's routes on `ROUTES`, in pass order.
fn vapor_nodes() -> Vec<NodeKey> {
    keys(&[route(GET_TODOS, 5, "GET /todos"), route(POST_TODOS, 6, "POST /todos"), route(GET_HELLO, 7, "GET /hello")])
}

fn vapor_refs() -> Vec<UnresolvedReference> {
    vec![
        reference(GET_TODOS, "TodoController@index", EdgeKind::References, 5),
        reference(POST_TODOS, "@create", EdgeKind::References, 6),
        reference(GET_HELLO, "greet", EdgeKind::Calls, 7),
    ]
}

fn fake_nodes(names: &[&'static str]) -> Vec<NodeKey> {
    names.iter().flat_map(|name| keys(&Fake(*name).extract(FILE, ROUTES).nodes)).collect()
}

fn fake_refs(names: &[&'static str]) -> Vec<UnresolvedReference> {
    names.iter().map(|name| reference(&format!("{name}:{FILE}"), &format!("{name}Target"), EdgeKind::Calls, 1)).collect()
}

fn run(frameworks: &[Arc<dyn FrameworkResolver>]) -> ExtractionResult {
    extract_from_source(FILE, ROUTES, Language::Swift, frameworks).unwrap_or_else(|e| panic!("{e:?}"))
}

/// `with` is the kernel's result on `ROUTES` with exactly `nodes` and `refs` appended.
fn assert_kernel_then(with: &ExtractionResult, nodes: Vec<NodeKey>, refs: Vec<UnresolvedReference>) {
    let kernel = extract_file(FILE, ROUTES, Language::Swift).unwrap_or_else(|e| panic!("{e:?}"));
    let mut expected_nodes = keys(&kernel.nodes);
    expected_nodes.extend(nodes);
    assert_eq!(keys(&with.nodes), expected_nodes);
    let mut expected_refs = kernel.unresolved_references.clone();
    expected_refs.extend(refs);
    assert_eq!(with.unresolved_references, expected_refs);
    assert_eq!(with.edges, kernel.edges);
    assert_eq!(with.errors, kernel.errors);
}

#[test]
fn p1_the_entry_has_the_contract_signature() {
    let entry: fn(&str, &str, Language, &[Arc<dyn FrameworkResolver>]) -> Result<ExtractionResult, KernelError> =
        extract_from_source;
    assert!(entry("a.yaml", "a: 1\n", Language::Yaml, &[]).is_ok());
}

#[test]
fn v1_vapor_routes_follow_the_kernel_nodes_in_pass_order() {
    let vapor = FrameworkRegistry::default().get("vapor").expect("vapor is registered");
    let with = run(&[vapor]);
    assert_kernel_then(&with, vapor_nodes(), vapor_refs());
    let routes = &with.nodes[with.nodes.len() - 3..];
    let spans: Vec<(&str, u32, u32)> =
        routes.iter().map(|n| (n.qualified_name.as_str(), n.start_column, n.end_column)).collect();
    let width = |text: &str| u32::try_from(text.len()).unwrap();
    assert_eq!(
        spans,
        vec![
            ("Sources/App/routes.swift::route:/todos", 0, width("app.get(\"todos\", use: todos.index")),
            ("Sources/App/routes.swift::route:/todos", 0, width("app.on(.POST, \"todos\", use: create")),
            ("Sources/App/routes.swift::route:/hello", 0, width("app.get(\"hello\") {")),
        ]
    );
    assert!(routes.iter().all(|n| n.file_path == FILE && n.language == Language::Swift));
}

#[test]
fn v1_swiftui_before_vapor_adds_the_same_as_vapor_alone() {
    let registry = FrameworkRegistry::default();
    let swiftui = registry.get("swiftui").expect("swiftui is registered");
    let vapor = registry.get("vapor").expect("vapor is registered");
    assert_kernel_then(&run(&[swiftui, vapor]), vapor_nodes(), vapor_refs());
}

#[test]
fn o1_the_registry_order_slice_keeps_its_order_through_the_entry() {
    let mut frameworks = FrameworkRegistry::default().all();
    frameworks.push(Arc::new(Fake("first")));
    frameworks.push(Arc::new(Fake("second")));
    let mut nodes = vapor_nodes();
    nodes.extend(fake_nodes(&["first", "second"]));
    let mut refs = vapor_refs();
    refs.extend(fake_refs(&["first", "second"]));
    assert_kernel_then(&run(&frameworks), nodes, refs);
}

#[test]
fn o1_a_slice_out_of_registry_order_is_not_resorted() {
    let vapor = FrameworkRegistry::default().get("vapor").expect("vapor is registered");
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![Arc::new(Fake("second")), vapor, Arc::new(Fake("first"))];
    let mut nodes = fake_nodes(&["second"]);
    nodes.extend(vapor_nodes());
    nodes.extend(fake_nodes(&["first"]));
    let mut refs = fake_refs(&["second"]);
    refs.extend(vapor_refs());
    refs.extend(fake_refs(&["first"]));
    assert_kernel_then(&run(&frameworks), nodes, refs);
}

#[test]
fn without_frameworks_the_entry_routes_like_extract_file_and_extract_markup_file() {
    let swift = run(&[]);
    assert_kernel_then(&swift, Vec::new(), Vec::new());
    let liquid = "{% render 'card' %}";
    let markup = extract_markup_file("layout/theme.liquid", liquid, Language::Liquid).unwrap_or_else(|e| panic!("{e:?}"));
    let routed = extract_from_source("layout/theme.liquid", liquid, Language::Liquid, &[]).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(keys(&routed.nodes), keys(&markup.nodes));
    assert_eq!(routed.unresolved_references, markup.unresolved_references);
    assert_eq!(routed.edges, markup.edges);
    assert_eq!(
        extract_from_source("a.cfc", "<cfcomponent/>", Language::Cfml, &[]).map(|r| r.nodes.len()),
        Err(KernelError::NotMarkup(Language::Cfml))
    );
}
