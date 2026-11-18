use ::extract_base::markup::now_ms;
use ::extract_base::rust::RustExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter_timed;
use ::extract_base::{ExtractCancel, KernelError};

const SOURCE: &str = "fn first() { second(); } fn second() { third(); } fn third() {}";

#[test]
fn zit_every_node_has_the_same_timestamp_within_the_call() {
    let before = now_ms();
    let result = extract_tree_sitter_timed("src/test.rs", SOURCE, &RustExtractor, &ExtractCancel::new())
        .expect("the walk succeeds");
    let after = now_ms();

    assert!(result.nodes.len() > 1);
    for node in &result.nodes {
        assert!((before..=after).contains(&node.updated_at), "{}: {} not in {before}..={after}", node.name, node.updated_at);
        assert_eq!(node.updated_at, result.nodes[0].updated_at, "{}", node.name);
    }
}

#[test]
fn zit_duration_is_finite_and_nonnegative() {
    let result = extract_tree_sitter_timed("src/test.rs", SOURCE, &RustExtractor, &ExtractCancel::new())
        .expect("the walk succeeds");
    assert!(result.duration_ms.is_finite());
    assert!(result.duration_ms >= 0.0);
}

#[test]
fn zit_set_token_returns_cancelled() {
    let cancel = ExtractCancel::new();
    cancel.set();
    let result = extract_tree_sitter_timed("src/test.rs", SOURCE, &RustExtractor, &cancel);
    assert!(matches!(result, Err(KernelError::Cancelled)));
}
