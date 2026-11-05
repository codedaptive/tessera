// Fork 4fdda779: __tests__/c-cpp-member-type-refs.test.ts:234-240.
use crate::extract::ccpp::CppExtractor;
use crate::extract::tree_sitter::extract_tree_sitter;
use crate::shared::{EdgeKind, ReferenceKind};

#[test]
fn frey_sibling_references_are_positioned_on_the_written_type_name() {
    let source = "struct a {\n  const struct b *x;\n  std::vector<ns::c> y;\n};\n";
    let result = extract_tree_sitter("pos.cc", source, &CppExtractor);
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(refs, [("b", 2, 15), ("ns::c", 3, 14)]);
}

