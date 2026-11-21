//! Tests for `is_fn_trait_type`.

use super::{group_rust_tokens, is_fn_trait_type, lex_rust_tokens};

/// Whether the path `name`, found by its first segment's last occurrence in `source`, heads an `Fn` trait type.
fn type_at(source: &str, name: &str) -> bool {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let at = tree
        .iter()
        .rposition(|token| {
            &source[token.start..token.end] == name.split("::").next().unwrap_or(name)
        })
        .expect("the name in the source");
    is_fn_trait_type(source, &tree, at, name)
}

#[test]
fn is_fn_trait_type_cases() {
    let mut failed = 0;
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
    ] {
        let result = std::panic::catch_unwind(|| {
            assert_eq!(type_at(source, name), expected, "source: {source}");
        });
        eprintln!("{}: {source}", if result.is_ok() { "PASS" } else { "FAIL" });
        failed += usize::from(result.is_err());
    }
    assert_eq!(failed, 0, "trait-type cases failed");
}
