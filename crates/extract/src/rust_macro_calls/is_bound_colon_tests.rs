//! Tests for `is_bound_colon`.

use super::{group_rust_tokens, is_bound_colon, lex_rust_tokens};

/// Whether the last `:` at the top level of `source` starts bounds.
fn last_colon_bounds(source: &str) -> bool {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let colon = tree
        .iter()
        .rposition(|token| &source[token.start..token.end] == ":")
        .expect("a : in the source");
    is_bound_colon(source, &tree, colon)
}

#[test]
fn colons_after_bounded_names_start_bounds() {
    for source in [
        "where T:",
        "where A: B, T:",
        "where for<'a> F:",
        "where Vec<T>:",
        "where std::vec::Vec<T>:",
        "trait Tr:",
        "trait Tr<T>:",
        "type Cb:",
        "<T:",
        "<A, F:",
        "fn g<T:",
        "struct S<A, T:",
        "enum E<A, F:",
        "union U<A, F:",
        "trait Tr<A, F:",
        "type T<A, F:",
        "impl<F:",
    ] {
        assert!(last_colon_bounds(source), "source: {source}");
    }
}

#[test]
fn other_colons_start_no_bounds() {
    for source in [
        "x:",
        "let x:",
        "a, x:",
        "a: x < y, f:",
        "a < b, c:",
        "where A: B; C, x:",
        "where A: B { } C, x:",
        ":",
    ] {
        assert!(!last_colon_bounds(source), "source: {source}");
    }
}
