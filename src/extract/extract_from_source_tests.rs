//! `extract_from_source` against the fork's `extractFromSource` (tree-sitter.ts 9718-9837, f2b04c92): the language
//! route, then the given frameworks' nodes and references appended in the order given.

use std::sync::{Arc, Mutex};

use super::extract_from_source::append_frameworks;
use super::extract_from_source::extract_from_source;
use super::{extract_file, extract_markup_file, KernelError};
use crate::resolve::context::ResolutionContext;
use crate::resolve::frameworks::{FrameworkExtractionResult, FrameworkRegistry, FrameworkResolver};
use crate::resolve::rust::RustMemo;
use crate::resolve::types::{ResolvedRef, UnresolvedRef};
use crate::shared::{
    Edge, EdgeKind, ExtractionError, ExtractionResult, Language, Node, NodeKind, ReferenceKind, Severity,
    UnresolvedReference,
};

/// A framework that adds one node and one reference per file and records each (file, content) it is handed.
struct Fake {
    name: &'static str,
    languages: Option<&'static [Language]>,
    seen: Mutex<Vec<(String, String)>>,
}

impl Fake {
    fn new(name: &'static str, languages: Option<&'static [Language]>) -> Arc<Fake> {
        Arc::new(Fake { name, languages, seen: Mutex::new(Vec::new()) })
    }

    fn seen(&self) -> Vec<(String, String)> {
        self.seen.lock().unwrap().clone()
    }
}

impl FrameworkResolver for Fake {
    fn name(&self) -> &str {
        self.name
    }
    fn languages(&self) -> Option<&[Language]> {
        self.languages
    }
    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(true)
    }
    fn resolve(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        None
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        self.seen.lock().unwrap().push((file.to_string(), content.to_string()));
        FrameworkExtractionResult {
            nodes: vec![fake_node(self.name, file)],
            references: vec![fake_ref(self.name, file)],
            ..Default::default()
        }
    }
}

/// A framework that keeps the trait's default (empty) `extract`.
struct NoExtract;

impl FrameworkResolver for NoExtract {
    fn name(&self) -> &str {
        "no-extract"
    }
    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(true)
    }
    fn resolve(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        None
    }
}

fn fake_node(name: &str, file: &str) -> Node {
    Node {
        id: format!("{name}:{file}"),
        kind: NodeKind::Route,
        name: format!("{name} route"),
        qualified_name: format!("{file}::{name}"),
        file_path: file.to_string(),
        language: Language::Unknown,
        start_line: 3,
        end_line: 4,
        start_column: 0,
        end_column: 9,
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

fn fake_ref(name: &str, file: &str) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: format!("{name}:{file}"),
        reference_name: format!("{name}Target"),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 3,
        column: 2,
        file_path: file.to_string(),
        language: Language::Unknown,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}

/// `fake_ref` as the entry must push it into the result.
fn converted(name: &str, file: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: format!("{name}:{file}"),
        reference_name: format!("{name}Target"),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 3,
        column: 2,
        file_path: Some(file.to_string()),
        language: Some(Language::Unknown),
        candidates: None,
        row_id: None,
    }
}

type NodeKey = (String, NodeKind, String, u32, u32);

/// Nodes by identity and position (`updated_at` is a clock reading).
fn keys(nodes: &[Node]) -> Vec<NodeKey> {
    nodes.iter().map(|n| (n.id.clone(), n.kind, n.name.clone(), n.start_line, n.end_line)).collect()
}

fn run(file: &str, content: &str, language: Language, frameworks: &[Arc<dyn FrameworkResolver>]) -> ExtractionResult {
    extract_from_source(file, content, language, frameworks).unwrap_or_else(|e| panic!("{file}: {e:?}"))
}

/// `with` equals `base` plus exactly the named fakes' additions, in that order.
fn assert_appended(with: &ExtractionResult, base: &ExtractionResult, file: &str, names: &[&str]) {
    let mut nodes = keys(&base.nodes);
    nodes.extend(names.iter().map(|name| keys(&[fake_node(name, file)]).remove(0)));
    assert_eq!(keys(&with.nodes), nodes);
    let mut refs = base.unresolved_references.clone();
    refs.extend(names.iter().map(|name| converted(name, file)));
    assert_eq!(with.unresolved_references, refs);
    assert_eq!(with.edges, base.edges);
    assert_eq!(with.errors, base.errors);
}

fn assert_same(with: &ExtractionResult, base: &ExtractionResult) {
    assert_appended(with, base, "", &[]);
}

const GO: &str = "package main\n\nfunc helper() int { return 1 }\n\nfunc main() { helper() }\n";
const VUE: &str =
    "<template><div @click=\"go()\">{{ msg }}</div></template>\n<script setup lang=\"ts\">\nfunction go(): void {}\n</script>\n";

#[test]
fn p3_a_vue_file_keeps_its_markup_nodes_first_then_the_framework_additions() {
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let base = extract_markup_file("src/App.vue", VUE, Language::Vue).unwrap();
    assert_eq!(base.nodes[0].kind, NodeKind::File);
    let with = run("src/App.vue", VUE, Language::Vue, &frameworks);
    assert_appended(&with, &base, "src/App.vue", &["fake"]);
}

#[test]
fn p4_a_language_with_no_extractor_is_not_markup_and_no_framework_runs() {
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    for (file, language) in [("app/Main.cfc", Language::Cfml), ("forms/Main.dfm", Language::Pascal)] {
        assert_eq!(
            extract_from_source(file, "object Form1: TForm1\nend\n", language, &frameworks),
            Err(KernelError::NotMarkup(language)),
            "{language}"
        );
    }
    assert_eq!(fake.seen(), Vec::<(String, String)>::new());
}

#[test]
fn p5_a_file_level_file_gets_only_the_framework_additions_and_keeps_duration_zero() {
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let with = run("config/routes.yaml", "name: test\n", Language::Yaml, &frameworks);
    assert_appended(&with, &ExtractionResult::default(), "config/routes.yaml", &["fake"]);
    assert!(with.edges.is_empty());
    assert_eq!(with.duration_ms, 0.0);
}

#[test]
fn p6_deferred_swift_runs_walker_then_vapor_and_fake() {
    let file = "Sources/App/routes.swift";
    let broken = "app.get(\"todos\", use: index)\nfunc f( {\n";
    assert!(matches!(extract_file(file, broken, Language::Swift), Err(KernelError::Defer(_))));
    let fake = Fake::new("fake", None);
    let vapor = FrameworkRegistry::default().get("vapor").unwrap();
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![vapor.clone(), fake.clone()];
    let result = extract_from_source(file, broken, Language::Swift, &frameworks);
    assert!(result.is_ok(), "deferred Swift must use the walker: {result:?}");
    let base = run(file, broken, Language::Swift, &[]);
    let with_vapor = run(file, broken, Language::Swift, &[vapor]);
    assert!(with_vapor.nodes.len() > base.nodes.len(), "Vapor must add a route");
    assert_appended(&result.unwrap(), &with_vapor, file, &["fake"]);
    assert_eq!(fake.seen(), vec![(file.to_string(), broken.to_string())]);
}

#[test]
fn p6_deferred_python_without_a_walker_returns_the_original_error_without_frameworks() {
    let file = "broken.py";
    let broken = "def f(:\n";
    let expected = extract_file(file, broken, Language::Python);
    assert!(matches!(expected, Err(KernelError::Defer(_))), "{expected:?}");
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    assert_eq!(extract_from_source(file, broken, Language::Python, &frameworks), expected);
    assert!(fake.seen().is_empty());
}

#[test]
fn defer_fallback_clean_swift_keeps_kernel_result_before_frameworks() {
    let file = "Sources/App/Clean.swift";
    let source = "struct A { func f() -> Int { 1 } }\n";
    let base = extract_file(file, source, Language::Swift).unwrap();
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let result = run(file, source, Language::Swift, &frameworks);
    assert_appended(&result, &base, file, &["fake"]);
    assert_eq!(fake.seen(), vec![(file.to_string(), source.to_string())]);
}

#[test]
fn p7_cpp_macro_methods_come_before_the_framework_additions() {
    let text = "#define A(C) int C##_f(void) { return 0; } int C::f(void) { return 1; }\nint y = A(x);\n";
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let base = extract_file("a.cpp", text, Language::Cpp).unwrap();
    assert_eq!(base.nodes.last().map(|n| n.qualified_name.as_str()), Some("x::f"));
    let with = run("a.cpp", text, Language::Cpp, &frameworks);
    assert_appended(&with, &base, "a.cpp", &["fake"]);
    assert_eq!(with.nodes[with.nodes.len() - 2].qualified_name, "x::f");
}

#[test]
fn p8_no_frameworks_gives_exactly_the_language_result() {
    let go = run("cmd/main.go", GO, Language::Go, &[]);
    assert_same(&go, &extract_file("cmd/main.go", GO, Language::Go).unwrap());
    let vue = run("src/App.vue", VUE, Language::Vue, &[]);
    assert_same(&vue, &extract_markup_file("src/App.vue", VUE, Language::Vue).unwrap());
}

#[test]
fn p9_a_framework_with_an_empty_language_list_adds_nothing() {
    let fake = Fake::new("nowhere", Some(&[]));
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let with = run("cmd/main.go", GO, Language::Go, &frameworks);
    assert_same(&with, &extract_file("cmd/main.go", GO, Language::Go).unwrap());
    assert_eq!(fake.seen(), Vec::<(String, String)>::new());
}

#[test]
fn p9_a_framework_for_another_language_adds_nothing() {
    let fake = Fake::new("swift-only", Some(&[Language::Swift]));
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let ts = "export function go(): void {}\n";
    let with = run("src/app.ts", ts, Language::Typescript, &frameworks);
    assert_same(&with, &extract_file("src/app.ts", ts, Language::Typescript).unwrap());
    assert_eq!(fake.seen(), Vec::<(String, String)>::new());
}

#[test]
fn p9_a_framework_without_a_language_list_applies_everywhere() {
    let fake = Fake::new("universal", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let ts = "export function go(): void {}\n";
    let with = run("src/app.ts", ts, Language::Typescript, &frameworks);
    assert_appended(&with, &extract_file("src/app.ts", ts, Language::Typescript).unwrap(), "src/app.ts", &["universal"]);
}

#[test]
fn p10_a_framework_without_an_extractor_adds_nothing() {
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![Arc::new(NoExtract)];
    let with = run("cmd/main.go", GO, Language::Go, &frameworks);
    assert_same(&with, &extract_file("cmd/main.go", GO, Language::Go).unwrap());
}

#[test]
fn p11_each_framework_receives_the_path_and_the_source_as_written() {
    // C# is pre-parsed (its `#if` lines blanked) before the kernel; frameworks read the caller's text.
    let cs = "class A {\n#if X\n  void F() {}\n#endif\n}\n";
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    run("src/A.cs", cs, Language::Csharp, &frameworks);
    assert_eq!(fake.seen(), vec![("src/A.cs".to_string(), cs.to_string())]);
}

#[test]
fn p11_framework_nodes_and_references_follow_the_language_own() {
    let fake = Fake::new("fake", None);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let base = extract_file("cmd/main.go", GO, Language::Go).unwrap();
    assert!(!base.unresolved_references.is_empty());
    let with = run("cmd/main.go", GO, Language::Go, &frameworks);
    assert_appended(&with, &base, "cmd/main.go", &["fake"]);
}

#[test]
fn o1_frameworks_run_in_the_order_given() {
    let base = extract_file("cmd/main.go", GO, Language::Go).unwrap();
    let (a, b) = (Fake::new("a", None), Fake::new("b", None));
    let forward: Vec<Arc<dyn FrameworkResolver>> = vec![a.clone(), b.clone()];
    assert_appended(&run("cmd/main.go", GO, Language::Go, &forward), &base, "cmd/main.go", &["a", "b"]);
    let backward: Vec<Arc<dyn FrameworkResolver>> = vec![b, a];
    assert_appended(&run("cmd/main.go", GO, Language::Go, &backward), &base, "cmd/main.go", &["b", "a"]);
}

#[test]
fn p13_the_framework_step_keeps_duration_edges_and_errors_exactly() {
    let edge = Edge {
        source: "file:cmd/main.go".to_string(),
        target: "func:cmd/main.go:main".to_string(),
        kind: EdgeKind::Contains,
        metadata: None,
        line: Some(5),
        column: Some(0),
        provenance: None,
    };
    let error = ExtractionError {
        message: "kept as extracted".to_string(),
        file_path: Some("cmd/main.go".to_string()),
        line: Some(2),
        column: Some(1),
        severity: Severity::Warning,
        code: None,
    };
    let language_node = fake_node("language", "cmd/main.go");
    let mut result = ExtractionResult {
        nodes: vec![language_node.clone()],
        edges: vec![edge.clone()],
        unresolved_references: Vec::new(),
        errors: vec![error.clone()],
        duration_ms: 37.625,
    };
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![Fake::new("fake", None)];
    append_frameworks(&mut result, "cmd/main.go", GO, Language::Go, &frameworks);
    assert_eq!(result.duration_ms.to_bits(), 37.625_f64.to_bits());
    assert_eq!(result.edges, vec![edge]);
    assert_eq!(result.errors, vec![error]);
    assert_eq!(keys(&result.nodes), keys(&[language_node, fake_node("fake", "cmd/main.go")]));
    assert_eq!(result.unresolved_references, vec![converted("fake", "cmd/main.go")]);
}
