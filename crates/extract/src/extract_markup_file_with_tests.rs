use super::extract_markup_file_with::extract_markup_file_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, NodeKind};

fn node_list(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().map(|n| (n.kind, n.name.as_str())).collect()
}

#[test]
fn set_token_cancels_erlang() {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_markup_file_with("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang, &cancel), Err(KernelError::Cancelled));
}

#[test]
fn unset_token_preserves_erlang_result() {
    let result = extract_markup_file_with("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang, &ExtractCancel::new()).unwrap();
    assert_eq!(node_list(&result), [(NodeKind::File, "m.erl"), (NodeKind::Namespace, "m"), (NodeKind::Function, "f")]);
}

#[test]
fn unset_token_preserves_vue_result() {
    let source = "<template><div>Hello</div></template>\n";
    let result = extract_markup_file_with("App.vue", source, Language::Vue, &ExtractCancel::new()).unwrap();
    assert_eq!(node_list(&result), [(NodeKind::File, "App.vue"), (NodeKind::Component, "App")]);
}

#[test]
fn unset_token_returns_not_markup_for_unserved_language() {
    assert_eq!(extract_markup_file_with("a.x", "x", Language::Unknown, &ExtractCancel::new()), Err(KernelError::NotMarkup(Language::Unknown)));
}
