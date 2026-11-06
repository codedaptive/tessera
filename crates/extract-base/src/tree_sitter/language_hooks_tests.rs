use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, LanguageHooks,
    MetadataHooks, WalkerOptions,
};
use crate::shared::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;

struct Preparse;
impl LanguageHooks for Preparse {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("token", "param"))
    }
}
struct Signature;
impl MetadataHooks for Signature {
    fn signature(&self, node: Node, source: &str) -> Option<String> {
        Some(source[node.byte_range()].to_string())
    }
}
#[test]
fn offset_preserving_preparse_keeps_spans_and_can_read_the_signature_as_written() {
    let result = run(
        "fn f(token: i32) {}",
        &Config {
            hooks: Box::new(Preparse),
            metadata: Box::new(Signature),
            options: || WalkerOptions {
                signature_as_written: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "f").start_column, 0);
    assert_eq!(
        named(&result, "f").signature.as_deref(),
        Some("fn f(token: i32) {}")
    );
}

struct Ambient;
impl LanguageHooks for Ambient {
    fn is_ambient_function(&self, _node: Node, _file_path: &str) -> bool {
        true
    }
}
#[test]
fn a_bodiless_function_signature_is_a_function_only_where_the_hook_marks_it_ambient() {
    let source = "declare function f(a: number): void;";
    let not_ambient = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            functions: &["function_declaration"],
            ..Default::default()
        },
    );
    assert!(!not_ambient.nodes.iter().any(|n| n.name == "f"));
    let ambient = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            functions: &["function_declaration"],
            hooks: Box::new(Ambient),
            ..Default::default()
        },
    );
    assert_eq!(named(&ambient, "f").kind, NodeKind::Function);
}

struct BlankTypeKeyword {
    as_written: bool,
}
impl LanguageHooks for BlankTypeKeyword {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("type ", "     "))
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        self.as_written
    }
}
#[test]
fn a_re_export_keeps_its_statement_as_written_only_when_the_hook_asks() {
    let source = "export type * from './x';";
    let blanked = format!("export{}* from './x';", " ".repeat(6));
    for (as_written, expected) in [(false, blanked), (true, source.to_string())] {
        let result = extract_tree_sitter(
            "src/test.ts",
            source,
            &CallableFixture {
                imports: &["export_statement"],
                hooks: Box::new(BlankTypeKeyword { as_written }),
                ..Default::default()
            },
        );
        let import = result
            .nodes
            .iter()
            .find(|n| n.kind == NodeKind::Import)
            .expect("an import node for the re-export");
        assert_eq!(
            import.signature.as_deref(),
            Some(expected.as_str()),
            "as_written={as_written}"
        );
    }
}
