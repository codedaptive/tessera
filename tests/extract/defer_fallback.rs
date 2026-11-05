//! Fork walker goldens: for each Swift NAME in fixtures/defer_fallback, run
//! `node /Users/bob/devlop/team-tessera/workcrews/extract/scratchpad/defer-fallback/harness/fork-extract.js <worktree>/tests/extract/fixtures/defer_fallback NAME swift > <worktree>/tests/extract/golden/defer_fallback/NAME.json`.
//! The harness uses packaged codegraph 1.6.2-sm.12, commit 4fdda779, without the native kernel.

use serde_json::{json, Value};
use tessera::extract::{extract_file, extract_from_source, KernelError};
use tessera::shared::{ExtractionResult, Language};

pub(crate) fn full_result(result: &ExtractionResult) -> Value {
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors})
}

fn check(name: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
    let kernel = extract_file(name, &source, Language::Swift);
    assert!(matches!(kernel, Err(KernelError::Defer(_))), "fixture must defer: {kernel:?}");
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback").join(format!("{name}.json"))).unwrap()).unwrap();
    let actual = extract_from_source(name, &source, Language::Swift, &[]).expect("walker fallback");
    assert_eq!(full_result(&actual), expected, "{name}");
}

#[test]
fn defer_fallback_swift_declarations_match_fork() { check("declarations.swift"); }

#[test]
#[ignore = "grammar: R-1 known difference row 14 (parity-known-differences.md): the fork's tree-sitter-swift.wasm is built from the unpatched 0.7.3 scanner and our kernel's native grammar carries the 1ULL try! fix, so recovery after `try await` nests the next member only in the fork; re-enable if the grammars converge"]
fn defer_fallback_swift_try_await_reproduces_fork_nesting() { check("try_await.swift"); }

#[test]
fn defer_fallback_swift_composition_matches_fork() { check("composition.swift"); }

#[test]
fn defer_fallback_clean_swift_retains_kernel_result() {
    let source = "struct A { func f() -> Int { 1 } }\n";
    let kernel = extract_file("A.swift", source, Language::Swift).unwrap();
    let result = extract_from_source("A.swift", source, Language::Swift, &[]).unwrap();
    assert_eq!(full_result(&result), full_result(&kernel));
}

#[test]
fn defer_fallback_deep_swift_is_safe_on_a_small_stack() {
    let source = format!("func f() {{\n{}1{}\n}}\nfunc broken( {{\n", "(".repeat(5000), ")".repeat(5000));
    let result = std::thread::Builder::new().stack_size(1 << 20).spawn(move || {
        assert!(matches!(extract_file("deep.swift", &source, Language::Swift), Err(KernelError::Defer(_))));
        extract_from_source("deep.swift", &source, Language::Swift, &[])
    }).unwrap().join().expect("small-stack extraction panicked");
    assert!(matches!(result, Ok(_) | Err(KernelError::Defer(_))), "{result:?}");
}
