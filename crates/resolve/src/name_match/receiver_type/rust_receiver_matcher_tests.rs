//! The two shared Rust patterns keep the fork's pattern order and capitalized-head policy.

use super::rust_receiver_matcher::rust_receiver_matcher;

#[test]
fn u3_constructed_let_patterns_precede_annotation_patterns() {
    let read = rust_receiver_matcher("pool").unwrap();
    assert_eq!(
        read("let mut pool: Other = &mut Pool::new();"),
        ["Pool", "Other"]
    );
    assert_eq!(read("let pool= Pool { value: 0 };"), ["Pool"]);
    assert_eq!(read("let pool= Pool;"), ["Pool"]);
}

#[test]
fn u3_parameters_and_closures_need_no_let() {
    let read = rust_receiver_matcher("pool").unwrap();
    assert_eq!(read("fn use_pool(pool: &mut Pool) {}"), ["Pool"]);
    assert_eq!(read("|pool: Pool| pool.len()"), ["Pool"]);
    assert!(read("let other_pool = Pool::new();").is_empty());
    assert!(read("pool = Pool::new();").is_empty());
    assert!(read("let pool = factory();").is_empty());
}
