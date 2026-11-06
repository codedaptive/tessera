use super::swift_decl_of::swift_decl_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_project_type_and_an_extended_outside_one() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "A.swift",
        "class Leaf: Base {}\nextension Sequence: Marker {}\n",
    );
    let mut leaf = node(
        "1",
        NodeKind::Class,
        "Leaf",
        "Leaf",
        "A.swift",
        Language::Swift,
        1,
    );
    leaf.end_line = 1;
    let mut seq = node(
        "2",
        NodeKind::Class,
        "Sequence",
        "Sequence",
        "A.swift",
        Language::Swift,
        2,
    );
    seq.end_line = 2;
    ctx.add_node(leaf);
    ctx.add_node(seq);
    assert_eq!(
        swift_decl_of("Leaf", &ctx),
        (vec!["Base".to_string()], true)
    );
    assert_eq!(
        swift_decl_of("Sequence", &ctx),
        (vec!["Marker".to_string()], false)
    );
}

#[test]
fn std_and_system_types_bring_their_own_supers() {
    let ctx = MemoryContext::default();
    assert_eq!(
        swift_decl_of("Collection", &ctx),
        (vec!["Sequence".to_string()], false)
    );
    assert_eq!(
        swift_decl_of("UIButton", &ctx),
        (vec!["UIControl".to_string()], false)
    );
}
