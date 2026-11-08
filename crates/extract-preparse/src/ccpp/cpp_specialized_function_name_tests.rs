//! Fork c-cpp.ts:415-429 at 4fdda779, cppSpecializedFunctionName.

use super::cpp_specialized_function_name::cpp_specialized_function_name;

#[test]
fn explicit_function_specializations_are_named_without_arguments() {
    let source = "template <> void Swap<Foo>() {} void plain() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let template = root.named_child(0).unwrap();
    assert_eq!(cpp_specialized_function_name(template.named_child(1).unwrap(), source).as_deref(), Some("Swap"));
    assert_eq!(cpp_specialized_function_name(root.named_child(1).unwrap(), source), None);
    assert_eq!(cpp_specialized_function_name(template, source), None);
}
