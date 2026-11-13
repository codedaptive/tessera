use super::{extract_tree_sitter_with, test_support::Config, ExtractorContext, LanguageHooks};
use crate::{ExtractCancel, KernelError};
use ::shared::{EdgeKind, ExtractionError, ExtractionResult, NodeKind, ReferenceKind, Severity};
use std::cell::Cell;
use std::rc::Rc;
use tree_sitter::Node;

const SOURCE: &str = "fn first() { second(); } fn second() { third(); } fn third() {}";

/// `third` is passed as a value, so only the final `flush_fn_refs` emits its reference (a `FunctionRef`).
const FN_REF_SOURCE: &str = "fn first() { second(third); } fn second() {} fn third() {}";

#[test]
fn already_set_token_returns_cancelled() {
    let cancel = ExtractCancel::new();
    cancel.set();
    let result = extract_tree_sitter_with("src/test.rs", SOURCE, &Config::default(), &cancel);
    assert!(matches!(result, Err(KernelError::Cancelled)));
}

fn never_cancelled(source: &str) -> ExtractionResult {
    extract_tree_sitter_with("src/test.rs", source, &Config::default(), &ExtractCancel::new())
        .expect("a token nobody sets never cancels")
}

fn node_list(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().map(|n| (n.kind, n.name.as_str())).collect()
}

/// Each unresolved reference as (kind, called name, name of the node it is from).
fn ref_list(result: &ExtractionResult) -> Vec<(ReferenceKind, &str, &str)> {
    result
        .unresolved_references
        .iter()
        .map(|r| {
            let from = result.nodes.iter().find(|n| n.id == r.from_node_id).map_or("?", |n| n.name.as_str());
            (r.reference_kind, r.reference_name.as_str(), from)
        })
        .collect()
}

#[test]
fn never_set_token_extracts_declarations_and_calls() {
    let result = never_cancelled(SOURCE);
    assert_eq!(
        node_list(&result),
        [
            (NodeKind::File, "test.rs"),
            (NodeKind::Function, "first"),
            (NodeKind::Function, "second"),
            (NodeKind::Function, "third"),
        ]
    );
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    assert_eq!(ref_list(&result), [(calls, "second", "first"), (calls, "third", "second")]);
    assert!(result.errors.is_empty(), "{:?}", result.errors);
}

#[test]
fn never_set_token_flushes_function_value_references() {
    let result = never_cancelled(FN_REF_SOURCE);
    assert_eq!(
        ref_list(&result),
        [
            (ReferenceKind::Edge(EdgeKind::Calls), "second", "first"),
            (ReferenceKind::FunctionRef, "third", "first"),
        ]
    );
}

#[test]
fn never_set_token_reports_a_parse_with_no_symbols() {
    let result = never_cancelled("let = ;");
    assert_eq!(node_list(&result), [(NodeKind::File, "test.rs")]);
    assert_eq!(
        result.errors,
        [ExtractionError {
            message: "src/test.rs: parse produced no symbols (tree has errors) — the file is indexed but contributes nothing to the graph".into(),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Warning,
            code: Some("parse_error".into()),
        }]
    );
}

struct CancelOnFirstVisit(Rc<Cell<usize>>);

impl LanguageHooks for CancelOnFirstVisit {
    fn visit_node(&self, _node: Node, ctx: &mut ExtractorContext) -> bool {
        self.0.set(self.0.get() + 1);
        ctx.cancel.set();
        false
    }
}

#[test]
fn cancellation_in_hook_stops_the_walk_after_one_visit() {
    let calls = Rc::new(Cell::new(0));
    let config = Config {
        hooks: Box::new(CancelOnFirstVisit(Rc::clone(&calls))),
        ..Default::default()
    };
    let result = extract_tree_sitter_with("src/test.rs", SOURCE, &config, &ExtractCancel::new());
    assert!(matches!(result, Err(KernelError::Cancelled)));
    assert_eq!(calls.get(), 1);
}
