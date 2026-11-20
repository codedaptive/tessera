//! Tests for `opens_generic`.

use super::{group_rust_tokens, lex_rust_tokens, opens_generic};

/// Whether the first `<` or `<<` in `source` opens generic arguments.
fn first_opens(source: &str) -> bool {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let at = tree
        .iter()
        .position(|token| matches!(&source[token.start..token.end], "<" | "<<"))
        .expect("a < in the source");
    opens_generic(source, &tree, at)
}

#[test]
fn turbofish_and_names_in_type_position_open_generics() {
    for source in [
        "f::<A, B>()",
        "x as Vec<u8>",
        "dyn Tr<u8>",
        "x: HashMap<K, V>",
        "-> Box<u8>",
        "&Vec<u8>",
        "a::Vec<u8>",
    ] {
        assert!(first_opens(source), "source: {source}");
    }
}

#[test]
fn comparisons_and_shifts_open_nothing() {
    for source in ["a < b", "a << g()", "f() < b", "x.len() < 3", "< T as Tr >"] {
        assert!(!first_opens(source), "source: {source}");
    }
}
