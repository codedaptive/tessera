use super::match_vb_type_member_read_tests::{reference, vb};
use super::vb_own_member;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:472, :1788-1791 prefers a shared member with the same qualified name.
#[test]
fn zut_shared_member_wins_over_instance_member() {
    let mut ctx = MemoryContext::default();
    let owner = vb("box", NodeKind::Class, "Box", "Box", "Box.vb", 1, 4);
    let mut instance = vb(
        "instance",
        NodeKind::Property,
        "Size",
        "Box::Size",
        "Box.vb",
        2,
        2,
    );
    instance.is_static = Some(false);
    let mut shared = vb(
        "shared",
        NodeKind::Field,
        "Size",
        "Box::Size",
        "Box.vb",
        3,
        3,
    );
    shared.is_static = Some(true);
    ctx.add_node(instance);
    ctx.add_node(shared);
    let r = reference("move", "Box.Size", "Caller.vb", 3);
    assert_eq!(
        vb_own_member(&[owner], "Size", &r, &ctx).map(|n| n.id),
        Some("shared".into())
    );
}

// Fork vbnet-receivers.ts:472, :1782-1785 retries bracketed names and ignores the source node.
#[test]
fn zut_bracketed_member_is_found_but_source_member_is_excluded() {
    let mut ctx = MemoryContext::default();
    let owner = vb("box", NodeKind::Class, "Box", "Box", "Box.vb", 1, 3);
    ctx.add_node(vb(
        "field",
        NodeKind::Field,
        "[Size]",
        "Box::[Size]",
        "Box.vb",
        2,
        2,
    ));
    let mut r = reference("move", "Box.Size", "Caller.vb", 3);
    assert_eq!(
        vb_own_member(&[owner.clone()], "Size", &r, &ctx).map(|n| n.id),
        Some("field".into())
    );
    r.from_node_id = "field".into();
    assert!(vb_own_member(&[owner], "Size", &r, &ctx).is_none());
}
