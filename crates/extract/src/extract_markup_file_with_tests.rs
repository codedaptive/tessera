use super::extract_markup_file;
use super::extract_markup_file_with::extract_markup_file_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, Node, NodeKind};

type NodeKey = (String, NodeKind, String, u32, u32);

fn keys(nodes: &[Node]) -> Vec<NodeKey> {
    nodes.iter().map(|n| (n.id.clone(), n.kind, n.name.clone(), n.start_line, n.end_line)).collect()
}

fn assert_same(actual: &ExtractionResult, expected: &ExtractionResult) {
    assert_eq!(keys(&actual.nodes), keys(&expected.nodes));
    assert_eq!(actual.edges, expected.edges);
    assert_eq!(actual.unresolved_references, expected.unresolved_references);
    assert_eq!(actual.errors, expected.errors);
}

#[test]
fn set_token_cancels_erlang() {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_markup_file_with("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang, &cancel), Err(KernelError::Cancelled));
}

#[test]
fn unset_token_preserves_erlang_result() {
    let (path, source, language) = ("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang);
    let expected = extract_markup_file(path, source, language).unwrap();
    let actual = extract_markup_file_with(path, source, language, &ExtractCancel::new()).unwrap();
    assert_same(&actual, &expected);
}

#[test]
fn unset_token_preserves_vue_result() {
    let (path, source, language) = ("App.vue", "<template><div>Hello</div></template>\n", Language::Vue);
    let expected = extract_markup_file(path, source, language).unwrap();
    let actual = extract_markup_file_with(path, source, language, &ExtractCancel::new()).unwrap();
    assert_same(&actual, &expected);
}

#[test]
fn unset_token_returns_not_markup_for_unserved_language() {
    assert_eq!(extract_markup_file_with("a.x", "x", Language::Unknown, &ExtractCancel::new()), Err(KernelError::NotMarkup(Language::Unknown)));
}
