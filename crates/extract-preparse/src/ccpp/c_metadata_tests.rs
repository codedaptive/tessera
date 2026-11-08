//! Fork c-cpp.ts:575-594 at 4fdda779, C const and return-type hooks.

use super::CExtractor;
use ::extract_base::tree_sitter::MetadataHooks;

#[test]
fn c_const_and_return_type_hooks_read_the_parsed_declaration() {
    let source = "const int value = 1; int plain; Widget *make(void) { return 0; } int count(void) { return 0; }";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    assert!(CExtractor.is_const_in(root.named_child(0).unwrap(), source));
    assert!(!CExtractor.is_const_in(root.named_child(1).unwrap(), source));
    assert_eq!(CExtractor.return_type(root.named_child(2).unwrap(), source).as_deref(), Some("Widget"));
    assert_eq!(CExtractor.return_type(root.named_child(3).unwrap(), source), None);
    assert_eq!(CExtractor.return_type(root, source), None);
}
