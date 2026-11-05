// Fork 4fdda779: src/extraction/languages/rust.ts:133-150.
use super::RustExtractor;
use crate::extract::tree_sitter::MetadataHooks;
use crate::shared::Visibility;

#[test]
fn frey_sibling_rust_metadata_keeps_signature_and_pub_visibility() {
    let source = "pub(crate) fn f(x: &Foo) -> Vec<Bar> { loop {} }";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&crate::langs::grammar_for("rust").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let node = tree.root_node().named_child(0).unwrap();
    let extractor = RustExtractor::default();
    assert_eq!(extractor.visibility_in(node, source), Some(Visibility::Public));
    assert_eq!(extractor.signature(node, source).as_deref(), Some("(x: &Foo) -> Vec<Bar>"));
}
