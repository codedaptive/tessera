// Fork 4fdda779: src/extraction/languages/c-cpp.ts:78-120; __tests__/c-cpp-member-type-refs.test.ts:214-231.
use crate::extract::ccpp::CExtractor;
use crate::extract::tree_sitter::extract_tree_sitter;
use crate::shared::{EdgeKind, ReferenceKind};

#[test]
fn frey_sibling_anonymous_member_types_belong_to_the_holder() {
    let source = "struct holder { union { ev *inside; int n; }; };";
    let result = extract_tree_sitter("a.h", source, &CExtractor);
    let holder = result.nodes.iter().find(|n| n.name == "holder").unwrap();
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.from_node_id == holder.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| r.reference_name.as_str()).collect();
    assert_eq!(refs, ["ev"]);
}
