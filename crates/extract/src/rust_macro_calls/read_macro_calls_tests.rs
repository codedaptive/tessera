//! Tests for `read_macro_calls`.

use super::{group_rust_tokens, lex_rust_tokens, read_macro_calls};

fn calls(source: &str) -> Vec<(usize, String)> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut out = Vec::new();
    read_macro_calls(source, &tree, &mut out);
    out
}

#[test]
fn reads_each_chain_at_its_own_head() {
    let expected =
        [(0, "f"), (6, "x.g"), (14, "crate::h")].map(|(byte, name)| (byte, name.to_string()));
    assert_eq!(calls("f(); !x.g(); &crate::h()"), expected);
}

#[test]
fn reads_nested_macros_and_groups_but_not_attributes_or_definition_names() {
    let names: Vec<_> = calls("#[cfg(a())] fn d(x: u8) { m!(e()) } struct S(u8); { g() }")
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, ["e", "g"]);
}

#[test]
fn a_name_after_a_path_separator_starts_no_chain() {
    assert_eq!(calls("<T as Tr>::f()"), Vec::<(usize, String)>::new());
}
