use super::{
    extract_tree_sitter, extract_tree_sitter_with, test_support::Config, ExtractorContext,
    LanguageHooks,
};
use crate::{ExtractCancel, KernelError};
use std::cell::Cell;
use std::rc::Rc;
use tree_sitter::Node;

const SOURCE: &str = "fn first() { second(); } fn second() { third(); } fn third() {}";

#[test]
fn already_set_token_returns_cancelled() {
    let cancel = ExtractCancel::new();
    cancel.set();
    let result = extract_tree_sitter_with("src/test.rs", SOURCE, &Config::default(), &cancel);
    assert!(matches!(result, Err(KernelError::Cancelled)));
}

fn assert_same_output(source: &str, expect_error: bool) {
    let config = Config::default();
    let expected = extract_tree_sitter("src/test.rs", source, &config);
    let actual = extract_tree_sitter_with("src/test.rs", source, &config, &ExtractCancel::new())
        .unwrap();
    assert_eq!(!expected.errors.is_empty(), expect_error);
    if !expect_error {
        assert!(expected.nodes.len() >= 4);
        assert!(!expected.unresolved_references.is_empty());
    }
    let mut expected_nodes = expected.nodes;
    let mut actual_nodes = actual.nodes;
    // Extraction stamps nodes with the current time on each separate invocation.
    for node in expected_nodes.iter_mut().chain(actual_nodes.iter_mut()) {
        node.updated_at = 0;
    }
    assert_eq!(actual_nodes, expected_nodes);
    assert_eq!(actual.edges, expected.edges);
    assert_eq!(actual.unresolved_references, expected.unresolved_references);
    assert_eq!(actual.errors, expected.errors);
}

#[test]
fn never_set_token_preserves_results_for_declarations() {
    assert_same_output(SOURCE, false);
}

#[test]
fn never_set_token_preserves_results_for_parse_errors() {
    assert_same_output("let = ;", true);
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
