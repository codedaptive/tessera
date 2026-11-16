use super::test_support::{map_all, with_first};
use super::ObjcExtractor;
use ::extract_base::tree_sitter::MetadataHooks;

// objc.ts isStatic: `/^\s*\+/` on the method's text.
#[test]
fn zut_class_methods_are_static() {
    let source = "@implementation W\n+ (void)make {}\n- (void)run {}\n@end\n";
    let flags = map_all(source, "method_definition", |n| ObjcExtractor.is_static_in(n, source));
    assert_eq!(flags, [Some(true), Some(false)]);
}

// objc.ts isConst: isConstDeclaration, a direct `const` qualifier.
#[test]
fn zut_const_declarations_are_constants() {
    for (source, expected) in [("static const int kMax = 3;\n", true), ("static int counter = 0;\n", false)] {
        assert_eq!(with_first(source, "declaration", |n| ObjcExtractor.is_const_in(n, source)), expected, "{source}");
    }
}

// objc.ts getReturnType: the declared class.
#[test]
fn zut_return_type_is_the_declared_class() {
    let source = "@implementation W\n+ (Bar *)create { return 0; }\n@end\n";
    assert_eq!(with_first(source, "method_definition", |n| ObjcExtractor.return_type(n, source)).as_deref(), Some("Bar"));
}
