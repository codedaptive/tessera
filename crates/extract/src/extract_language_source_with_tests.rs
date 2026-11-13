use super::{extract_language_source, extract_language_source_with};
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

const PYTHON: (&str, &str, Language) = ("a.py", "def f():\n    pass\n", Language::Python);
const ERLANG: (&str, &str, Language) = ("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang);
const VUE: (&str, &str, Language) = ("App.vue", "<template><div>Hello</div></template>\n", Language::Vue);
const SWIFT: (&str, &str, Language) = ("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift);

fn assert_cancelled((path, source, language): (&str, &str, Language)) {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_language_source_with(path, source, language, &cancel), Err(KernelError::Cancelled));
}

fn assert_unchanged((path, source, language): (&str, &str, Language)) {
    let expected = extract_language_source(path, source, language).unwrap();
    let actual = extract_language_source_with(path, source, language, &ExtractCancel::new()).unwrap();
    assert_same(&actual, &expected);
}

#[test]
fn set_token_cancels_kernel_python() { assert_cancelled(PYTHON); }

#[test]
fn set_token_cancels_walker_erlang() { assert_cancelled(ERLANG); }

#[test]
fn set_token_cancels_markup_vue() { assert_cancelled(VUE); }

#[test]
fn set_token_cancels_deferred_swift() { assert_cancelled(SWIFT); }

#[test]
fn unset_token_preserves_python_result() { assert_unchanged(PYTHON); }

#[test]
fn unset_token_preserves_erlang_result() { assert_unchanged(ERLANG); }

#[test]
fn unset_token_preserves_vue_result() { assert_unchanged(VUE); }

#[test]
fn unset_token_preserves_deferred_swift_result() { assert_unchanged(SWIFT); }

#[test]
fn unset_token_preserves_python_defer() {
    let expected = extract_language_source("broken.py", "def f(:\n", Language::Python);
    assert!(matches!(expected, Err(KernelError::Defer(_))), "{expected:?}");
    assert_eq!(extract_language_source_with("broken.py", "def f(:\n", Language::Python, &ExtractCancel::new()), expected);
}
