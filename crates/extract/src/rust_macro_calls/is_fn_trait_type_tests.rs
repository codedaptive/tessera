//! Tests for `is_fn_trait_type`.

use super::{group_rust_tokens, is_fn_trait_type, lex_rust_tokens};

/// Whether the token `name` (its last occurrence in `source`) heads an `Fn` trait type.
fn type_at(source: &str, name: &str) -> bool {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let at = tree
        .iter()
        .rposition(|token| {
            &source[token.start..token.end] == name.rsplit("::").next().unwrap_or(name)
        })
        .expect("the name in the source");
    is_fn_trait_type(source, &tree, at, name)
}

#[test]
fn fn_traits_after_type_tokens_are_types() {
    for source in [
        "dyn Fn(u8)",
        "x: FnMut(u8)",
        "A + FnOnce()",
        "x as Box<Fn(u8)>",
        "-> Fn(u8)",
        "&Fn(u8)",
    ] {
        let name = if source.contains("FnMut") {
            "FnMut"
        } else if source.contains("FnOnce") {
            "FnOnce"
        } else {
            "Fn"
        };
        assert!(type_at(source, name), "source: {source}");
    }
    assert!(type_at("x: HashMap<K, Fn(u8)>", "Fn"));
}

#[test]
fn fn_traits_elsewhere_are_calls() {
    assert!(!type_at("Fn(u8)", "Fn"));
    assert!(!type_at("a; FnMut(u8)", "FnMut"));
    assert!(!type_at("a, Fn(u8)", "Fn"));
    assert!(!type_at("Vec<u8>, Fn(u8)", "Fn"));
    assert!(!type_at("a < b, Fn(x)", "Fn"));
}

#[test]
fn other_names_are_never_trait_types() {
    assert!(!type_at("dyn Other(u8)", "Other"));
}
