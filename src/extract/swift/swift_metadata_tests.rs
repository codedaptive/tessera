// Fork 4fdda779: src/extraction/languages/swift.ts:164-204.
use super::SwiftExtractor;
use crate::extract::tree_sitter::MetadataHooks;
use crate::shared::Visibility;

#[test]
fn frey_sibling_swift_visibility_defaults_internal_and_fileprivate_is_private() {
    for (source, expected) in [("func f() {}", Visibility::Internal),
        ("public func f() {}", Visibility::Public), ("fileprivate func f() {}", Visibility::Private)] {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&crate::langs::grammar_for("swift").unwrap()).unwrap();
        let tree = parser.parse(source, None).unwrap();
        assert_eq!(SwiftExtractor::default().visibility_in(tree.root_node().named_child(0).unwrap(), source), Some(expected));
    }
}
