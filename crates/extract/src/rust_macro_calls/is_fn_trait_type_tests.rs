//! Tests for `is_fn_trait_type`.

use super::{group_rust_tokens, is_fn_trait_type, lex_rust_tokens};

/// Whether the path `name`, found by its first segment's last occurrence in `source`, heads an `Fn` trait type.
fn type_at(source: &str, name: &str) -> bool {
    let grouped = group_rust_tokens(lex_rust_tokens(source));
    let first = name.split("::").next().unwrap_or(name);
    let position = source.rfind(first).expect("the name in the source");
    let mut tree = grouped.as_slice();
    while let Some(group) = tree
        .iter()
        .find(|token| !token.children.is_empty() && token.start < position && position < token.end)
    {
        tree = &group.children;
    }
    let at = tree
        .iter()
        .rposition(|token| {
            &source[token.start..token.end] == name.split("::").next().unwrap_or(name)
        })
        .expect("the name in the source");
    is_fn_trait_type(source, tree, at, name)
}

#[test]
fn is_fn_trait_type_cases() {
    for (source, name, expected) in [
        ("dyn Fn(u8)", "Fn", true),
        ("impl Fn(u8)", "Fn", true),
        ("-> Fn(u8)", "Fn", true),
        ("x as Box<Fn(u8)>", "Fn", true),
        ("x: HashMap<K, Fn(u8)>", "Fn", true),
        ("<T: FnMut(u8)>", "FnMut", true),
        ("<A, F: FnOnce()>", "FnOnce", true),
        ("where T: Fn(u8)", "Fn", true),
        ("where A: B, T: Fn(u8)", "Fn", true),
        ("dyn A + FnOnce()", "FnOnce", true),
        ("<T: Clone + Fn()>", "Fn", true),
        ("where T: ?Sized + Fn()", "Fn", true),
        ("&dyn Fn(u8)", "Fn", true),
        ("f: custom::Fn(1)", "custom::Fn", false),
        ("x + custom::Fn(1)", "custom::Fn", false),
        ("&custom::Fn(1)", "custom::Fn", false),
        ("x: FnMut(u8)", "FnMut", false),
        ("A + FnOnce()", "FnOnce", false),
        ("&Fn(u8)", "Fn", false),
        ("Fn(u8)", "Fn", false),
        ("a; FnMut(u8)", "FnMut", false),
        ("a, Fn(u8)", "Fn", false),
        ("Vec<u8>, Fn(u8)", "Fn", false),
        ("a < b, Fn(x)", "Fn", false),
        ("dyn Other(u8)", "Other", false),
        ("fn g<T: Fn(u8)>", "Fn", true),
        ("impl<F: FnOnce()>", "FnOnce", true),
        ("let x: Fn(u8)", "Fn", false),
        ("x: Fn(u8)", "Fn", false),
        ("where for<'a> F: Fn(&'a u8)", "Fn", true),
        ("where Vec<T>: Fn(u8)", "Fn", true),
        ("trait Tr: Fn(u8) {}", "Fn", true),
        ("trait Tr<T>: Fn(T) {}", "Fn", true),
        ("trait Tr: Send + Fn(u8) {}", "Fn", true),
        ("type Cb: Fn(u8);", "Fn", true),
        ("S { a: x < y, f: custom::Fn(1) }", "custom::Fn", false),
        ("a < b, c: custom::Fn(1)", "custom::Fn", false),
        ("x: y < z, f: custom::Fn(1)", "custom::Fn", false),
        ("impl Iterator<Item: Fn(u8)>", "Fn", true),
        ("dyn Iterator<Item: Fn(u8)>", "Fn", true),
        ("where T: Iterator<Item: Fn()>", "Fn", true),
        ("impl Tr<A, B: Fn()>", "Fn", true),
        ("<T: Tr<Item: Fn()>>", "Fn", true),
        ("where T: Clone + Tr<Item: Fn()>", "Fn", true),
        ("impl Tr<X<B: Fn()>>", "Fn", true),
        ("impl Tr<A, X<B: Fn()>>", "Fn", true),
        ("where F: Fn(u8) + FnOnce(u8)", "FnOnce", true),
        ("where T: Fn(u8) + Send + FnMut()", "FnMut", true),
        ("where F: Fn(u8) -> u8 + Fn(u16)", "Fn", true),
        ("where F: Fn(u8) + 'a + FnOnce()", "FnOnce", true),
        ("where F: Fn(u8) + Iterator<Item: Fn()>", "Fn", true),
        ("x + f(a) + custom::Fn(1)", "custom::Fn", false),
    ] {
        assert_eq!(type_at(source, name), expected, "source: {source}");
    }
}
