//! Tests for `bound_chain_start`.

use super::{bound_chain_start, group_rust_tokens, lex_rust_tokens};

/// The text from the chain's first bound up to the last `+` of `source`.
fn chain(source: &str) -> String {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let plus = tree
        .iter()
        .rposition(|token| &source[token.start..token.end] == "+")
        .expect("a + in the source");
    tree[bound_chain_start(source, &tree, plus)..plus]
        .iter()
        .map(|token| &source[token.start..token.end])
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn walks_back_over_every_bound_of_the_list() {
    assert_eq!(chain("T: Clone + Send +"), "Clone + Send");
    assert_eq!(
        chain("dyn 'a + ?Sized + std::fmt::Debug +"),
        "'a + ? Sized + std :: fmt :: Debug"
    );
    assert_eq!(
        chain("impl Into<u8> + Iterator<Item = u8> +"),
        "Into < u8 > + Iterator < Item = u8 >"
    );
    assert_eq!(chain("Fn(u8) + Send +"), "Fn (u8) + Send");
    assert_eq!(
        chain("Fn(u8) -> u8 + 'a + FnOnce() +"),
        "Fn (u8) -> u8 + 'a + FnOnce ()"
    );
}

#[test]
fn stops_where_no_bound_is_written() {
    assert_eq!(chain("(a) +"), "");
    assert_eq!(chain("x == a +"), "a");
}
