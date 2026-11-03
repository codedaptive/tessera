use super::corpus_test_support::node;
use super::node_search_tokens::node_search_tokens;

#[test]
fn the_five_columns_are_tokenized_in_the_forks_order() {
    let mut n = node("function:ab12", "getUserName", "src/a.ts");
    n.docstring = Some("Returns the name".into());
    n.signature = Some("(id: string)".into());
    assert_eq!(
        node_search_tokens(&n),
        [
            "function",
            "ab12",        // id
            "getusername", // name: no camelCase split
            "src",
            "a",
            "ts",
            "getusername", // qualified_name
            "returns",
            "the",
            "name", // docstring
            "id",
            "string", // signature
        ]
    );
}

#[test]
fn a_token_never_runs_across_two_columns() {
    let mut n = node("x", "y", "f");
    n.qualified_name = "z".into();
    assert_eq!(node_search_tokens(&n), ["x", "y", "z"]);
}

#[test]
fn missing_docstring_and_signature_add_nothing() {
    let n = node("file:src/a/b.ts", "b.ts", "src/a/b.ts");
    // id `file src a b ts`, name `b ts`, qualified name `src/a/b.ts::b.ts`.
    assert_eq!(node_search_tokens(&n).len(), 5 + 2 + 6);
}
