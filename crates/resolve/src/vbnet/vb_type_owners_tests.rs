use super::match_vb_type_member_read_tests::{fixture, reference, vb};
use super::vb_type_owners;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:812-854 prefers a partial part in the reading file.
#[test]
fn zut_partial_owners_put_reading_file_first() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(vb(
        "shape",
        NodeKind::Class,
        "Shape",
        "Shape",
        "Shape.vb",
        1,
        2,
    ));
    ctx.add_node(vb(
        "designer",
        NodeKind::Class,
        "Shape",
        "Shape",
        "Shape.Designer.vb",
        1,
        2,
    ));
    let owners = vb_type_owners(
        "Shape",
        &reference("move", "Shape.Size", "Shape.Designer.vb", 2),
        &ctx,
    )
    .unwrap();
    assert_eq!(
        owners.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        vec!["designer", "shape"]
    );
}

// Fork vbnet-receivers.ts:745, :812-854 declines ambiguous names and nested types.
#[test]
fn zut_ambiguous_and_nested_owners_are_declined() {
    let mut ctx = fixture();
    ctx.add_node(vb("h1", NodeKind::Class, "Helper", "Helper", "A.vb", 1, 2));
    ctx.add_node(vb(
        "h2",
        NodeKind::Class,
        "Helper",
        "Lib::Helper",
        "B.vb",
        1,
        2,
    ));
    ctx.add_node(vb(
        "u1",
        NodeKind::Class,
        "UserData",
        "UserData",
        "Plugin/A.vb",
        1,
        2,
    ));
    ctx.add_node(vb(
        "u2",
        NodeKind::Class,
        "UserData",
        "UserData",
        "Plugin2/A.vb",
        1,
        2,
    ));
    ctx.add_node(vb(
        "parent",
        NodeKind::Class,
        "Detector",
        "Detector",
        "D.vb",
        1,
        3,
    ));
    ctx.add_node(vb(
        "nested",
        NodeKind::Class,
        "Data",
        "Detector::Data",
        "D.vb",
        2,
        2,
    ));
    let r = reference("move", "Helper.X", "Caller.vb", 3);
    for name in ["Helper", "UserData", "Data", "Missing"] {
        assert!(vb_type_owners(name, &r, &ctx).is_none(), "{name}");
    }
}
