use super::match_vb_type_member_read;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

pub(super) fn vb(
    id: &str,
    kind: NodeKind,
    name: &str,
    qn: &str,
    file: &str,
    start: u32,
    end: u32,
) -> Node {
    let mut n = node(id, kind, name, qn, file, Language::Vbnet, start);
    n.end_line = end;
    n
}

pub(super) fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Win32.vb", "Public Class Win32\n    Public Const SWP_NOSIZE As UInteger = &H1\n    Public Shared Sub Reload()\n    End Sub\n    Public Function Flags() As UInteger\n        Return Win32.SWP_NOSIZE\n    End Function\nEnd Class\n");
    ctx.add_file("Caller.vb", "Public Class Caller\n    Public Sub Move()\n        Dim f = Win32.SWP_NOSIZE\n    End Sub\n    Public Sub Shadow(Win32 As Object)\n        Dim g = Win32.SWP_NOSIZE\n    End Sub\nEnd Class\n");
    let mut field = vb(
        "field",
        NodeKind::Field,
        "SWP_NOSIZE",
        "Win32::SWP_NOSIZE",
        "Win32.vb",
        2,
        2,
    );
    field.is_static = Some(true);
    for n in [
        vb("win32", NodeKind::Class, "Win32", "Win32", "Win32.vb", 1, 8),
        field,
        vb(
            "reload",
            NodeKind::Method,
            "Reload",
            "Win32::Reload",
            "Win32.vb",
            3,
            4,
        ),
        vb(
            "flags",
            NodeKind::Method,
            "Flags",
            "Win32::Flags",
            "Win32.vb",
            5,
            7,
        ),
        vb(
            "caller",
            NodeKind::Class,
            "Caller",
            "Caller",
            "Caller.vb",
            1,
            8,
        ),
        vb(
            "move",
            NodeKind::Method,
            "Move",
            "Caller::Move",
            "Caller.vb",
            2,
            4,
        ),
        vb(
            "shadow",
            NodeKind::Method,
            "Shadow",
            "Caller::Shadow",
            "Caller.vb",
            5,
            7,
        ),
    ] {
        ctx.add_node(n);
    }
    ctx
}

pub(super) fn reference(from: &str, name: &str, file: &str, line: u32) -> UnresolvedRef {
    uref(
        from,
        name,
        EdgeKind::References.into(),
        file,
        Language::Vbnet,
        line,
    )
}

// Fork vbnet-receivers.ts:1563-1588, :1728-1804.
#[test]
fn zut_outside_member_read_returns_member_and_owner() {
    let got = match_vb_type_member_read(
        &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3),
        &fixture(),
    )
    .unwrap();
    assert_eq!(got.target_node_id, "field");
    assert_eq!(got.confidence, 0.9);
    assert_eq!(got.resolved_by, ResolvedBy::QualifiedName);
    assert_eq!(got.edge_kind, None);
    assert_eq!(got.also_targets.len(), 1);
    assert_eq!(got.also_targets[0].target_node_id, "win32");
    assert_eq!(got.also_targets[0].metadata, None);
}

// Fork vbnet-receivers.ts:1568-1588.
#[test]
fn zut_inside_member_read_omits_owner() {
    let got = match_vb_type_member_read(
        &reference("flags", "Win32.SWP_NOSIZE", "Win32.vb", 6),
        &fixture(),
    )
    .unwrap();
    assert_eq!(got.target_node_id, "field");
    assert!(got.also_targets.is_empty());
}

// Fork vbnet-receivers.ts:472, :812, :1778-1780.
#[test]
fn zut_type_name_is_exact_case_but_member_is_case_insensitive() {
    let ctx = fixture();
    assert!(match_vb_type_member_read(
        &reference("move", "win32.SWP_NOSIZE", "Caller.vb", 3),
        &ctx
    )
    .is_none());
    assert_eq!(
        match_vb_type_member_read(&reference("move", "Win32.swp_nosize", "Caller.vb", 3), &ctx)
            .map(|r| r.target_node_id),
        Some("field".into())
    );
}

// Fork vbnet-receivers.ts:1445, :1505, :1509, :1791-1799.
#[test]
fn zut_declines_shadow_methods_and_invalid_paths() {
    let ctx = fixture();
    assert!(match_vb_type_member_read(
        &reference("shadow", "Win32.SWP_NOSIZE", "Caller.vb", 6),
        &ctx
    )
    .is_none());
    for name in [
        "Win32.Reload",
        "{Win32}.SWP_NOSIZE",
        "Me.SWP_NOSIZE",
        "Win32.Inner.X",
    ] {
        assert!(
            match_vb_type_member_read(&reference("move", name, "Caller.vb", 3), &ctx).is_none(),
            "{name}"
        );
    }
}

// Fork vbnet-receivers.ts:1449 (`isVbMemberRead` :1448-1450).
#[test]
fn zut_declines_calls_and_foreign_language() {
    let ctx = fixture();
    let mut r = reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3);
    r.reference_kind = EdgeKind::Calls.into();
    assert!(match_vb_type_member_read(&r, &ctx).is_none());
    r.reference_kind = EdgeKind::References.into();
    r.language = Language::Python;
    assert!(match_vb_type_member_read(&r, &ctx).is_none());
}

// Fork vbnet-receivers.ts:1418, :1778 permits nested enum members.
#[test]
fn zut_nested_enum_is_a_member_read() {
    let mut ctx = fixture();
    ctx.add_node(vb(
        "enum",
        NodeKind::Enum,
        "ShowWindowCommands",
        "Win32::ShowWindowCommands",
        "Win32.vb",
        2,
        2,
    ));
    let got = match_vb_type_member_read(
        &reference("move", "Win32.ShowWindowCommands", "Caller.vb", 3),
        &ctx,
    )
    .unwrap();
    assert_eq!(got.target_node_id, "enum");
    assert_eq!(got.also_targets.len(), 1);
    assert_eq!(got.also_targets[0].target_node_id, "win32");
}

// Fork vbnet-receivers.ts:496-508, :1031: a Module's variable named like the type binds the name; a Module written
// under three attribute lines is not seen as one, so the read still goes through the type (TaskbarX's `Settings.X`).
#[test]
fn zut_module_variable_declines_but_module_past_the_window_does_not() {
    let mut ctx = fixture();
    ctx.add_file(
        "G.vb",
        "Public Module Globals\n    Public Win32 As Object\nEnd Module\n",
    );
    ctx.add_node(vb(
        "module",
        NodeKind::Class,
        "Globals",
        "Globals",
        "G.vb",
        1,
        3,
    ));
    ctx.add_node(vb(
        "global",
        NodeKind::Field,
        "Win32",
        "Globals::Win32",
        "G.vb",
        2,
        2,
    ));
    let r = reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3);
    assert!(match_vb_type_member_read(&r, &ctx).is_none());
    ctx.add_file("G.vb", "<First>\n<Second>\n<Third>\nPublic Module Globals\n    Public Win32 As Object\nEnd Module\n");
    assert_eq!(
        match_vb_type_member_read(&r, &ctx).map(|r| r.target_node_id),
        Some("field".into())
    );
}

// Fork vbnet-receivers.ts:1031: a field of the class around the read named like the type binds the name.
#[test]
fn zut_field_of_type_around_declines() {
    let mut ctx = fixture();
    ctx.add_node(vb(
        "caller_field",
        NodeKind::Field,
        "Win32",
        "Caller::Win32",
        "Caller.vb",
        1,
        1,
    ));
    assert!(match_vb_type_member_read(
        &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3),
        &ctx
    )
    .is_none());
}
