use super::{extract_language_source, extract_language_source_with};
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, NodeKind};

const PYTHON: (&str, &str, Language) = ("a.py", "def f():\n    pass\n", Language::Python);
const ERLANG: (&str, &str, Language) = ("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang);
const VUE: (&str, &str, Language) = ("App.vue", "<template><div>Hello</div></template>\n", Language::Vue);
const SWIFT: (&str, &str, Language) = ("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift);

fn assert_cancelled((path, source, language): (&str, &str, Language)) {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_language_source_with(path, source, language, &cancel), Err(KernelError::Cancelled));
}

fn never_cancelled((path, source, language): (&str, &str, Language)) -> ExtractionResult {
    let result = extract_language_source_with(path, source, language, &ExtractCancel::new());
    result.unwrap_or_else(|err| panic!("{path}: {err:?}"))
}

fn node_list(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().map(|n| (n.kind, n.name.as_str())).collect()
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
fn unset_token_preserves_python_result() {
    assert_eq!(node_list(&never_cancelled(PYTHON)), [(NodeKind::File, "a.py"), (NodeKind::Function, "f")]);
}

#[test]
fn unset_token_preserves_erlang_result() {
    assert_eq!(
        node_list(&never_cancelled(ERLANG)),
        [(NodeKind::File, "m.erl"), (NodeKind::Namespace, "m"), (NodeKind::Function, "f")]
    );
}

#[test]
fn unset_token_preserves_vue_result() {
    assert_eq!(node_list(&never_cancelled(VUE)), [(NodeKind::File, "App.vue"), (NodeKind::Component, "App")]);
}

/// The kernel defers this source; `Ok` shows the walker ran. The walker yields no node for the unclosed
/// `func f(`, so the file node stands alone.
#[test]
fn unset_token_preserves_deferred_swift_result() {
    assert_eq!(node_list(&never_cancelled(SWIFT)), [(NodeKind::File, "routes.swift")]);
}

#[test]
fn unset_token_preserves_python_defer() {
    let expected = extract_language_source("broken.py", "def f(:\n", Language::Python);
    assert!(matches!(expected, Err(KernelError::Defer(_))), "{expected:?}");
    assert_eq!(extract_language_source_with("broken.py", "def f(:\n", Language::Python, &ExtractCancel::new()), expected);
}
