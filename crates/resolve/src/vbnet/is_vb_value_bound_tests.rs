use super::is_vb_value_bound;
use super::match_vb_type_member_read_tests::{fixture, reference, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:406, :1185 checks the reading node's parameter and local bindings.
#[test]
fn zut_parameter_and_local_bind_the_receiver() {
    let mut ctx = fixture();
    assert!(is_vb_value_bound(
        "Win32",
        &reference("shadow", "Win32.SWP_NOSIZE", "Caller.vb", 6),
        &ctx
    ));
    ctx.add_file("Caller.vb", "Public Class Caller\n    Public Sub Move()\n        Dim Win32 = Nothing\n        Dim f = Win32.SWP_NOSIZE\n    End Sub\nEnd Class\n");
    assert!(is_vb_value_bound(
        "Win32",
        &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 4),
        &ctx
    ));
}

// Fork vbnet-receivers.ts:423, :1031 sees members in the enclosing type.
#[test]
fn zut_enclosing_field_binds_the_receiver() {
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
    assert!(is_vb_value_bound(
        "Win32",
        &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3),
        &ctx
    ));
}

// Fork vbnet-receivers.ts:496-508, :1031 detects a module's field.
#[test]
fn zut_module_field_binds_the_receiver() {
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
    assert!(is_vb_value_bound(
        "Win32",
        &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3),
        &ctx
    ));
}

// Fork vbnet-receivers.ts:496-508 does not see a module beyond its three-line window.
#[test]
fn zut_field_of_module_after_three_attribute_lines_does_not_bind() {
    let mut ctx = fixture();
    ctx.add_file("G.vb", "<First>\n<Second>\n<Third>\nFriend Module MySettingsProperty\n    Public Win32 As Object\nEnd Module\n");
    ctx.add_node(vb(
        "module",
        NodeKind::Class,
        "MySettingsProperty",
        "MySettingsProperty",
        "G.vb",
        1,
        6,
    ));
    ctx.add_node(vb(
        "global",
        NodeKind::Field,
        "Win32",
        "MySettingsProperty::Win32",
        "G.vb",
        5,
        5,
    ));
    assert!(!is_vb_value_bound(
        "Win32",
        &reference("move", "Win32.SWP_NOSIZE", "Caller.vb", 3),
        &ctx
    ));
}

// Fork vbnet-receivers.ts:575, :1031 walks the supertypes of the type around the read, transitively.
#[test]
fn zut_member_of_transitive_supertype_binds_the_receiver() {
    let mut ctx = fixture();
    ctx.add_file(
        "Root.vb",
        "Public Class Root\n    Protected Head As Object\nEnd Class\n",
    );
    ctx.add_node(vb("base", NodeKind::Class, "Base", "Base", "Base.vb", 1, 2));
    ctx.add_node(vb("root", NodeKind::Class, "Root", "Root", "Root.vb", 1, 3));
    ctx.add_node(vb(
        "head",
        NodeKind::Property,
        "Head",
        "Root::Head",
        "Root.vb",
        2,
        2,
    ));
    let r = reference("move", "Head.SWP_NOSIZE", "Caller.vb", 3);
    assert!(!is_vb_value_bound("Head", &r, &ctx));
    ctx.record_supertype("caller", "base");
    assert!(!is_vb_value_bound("Head", &r, &ctx));
    ctx.record_supertype("base", "root");
    assert!(is_vb_value_bound("Head", &r, &ctx));
}

/// `Caller.vb` with `form` on line 3 of `Move` and a read of `Head.SWP_NOSIZE` on line 4.
fn with_line(form: &str) -> MemoryContext {
    let mut ctx = fixture();
    ctx.add_file("Caller.vb", &format!("Public Class Caller\n    Public Sub Move()\n{form}\n        Dim f = Head.SWP_NOSIZE\n    End Sub\nEnd Class\n"));
    ctx
}

// Fork vbnet-receivers.ts:406 binds a name by each local declaration form, case aside.
#[test]
fn zut_each_local_form_binds_the_receiver() {
    let forms = [
        "        Static Head As Integer",
        "        Const Head = 1",
        "        Dim a As Integer, head = 2",
        "        For Each Head In items",
        "        For head = 1 To 3",
        "        Catch Head As Exception",
        "        Using Head = New Reader()",
        "        Dim q = From Head In items",
        "        Dim [Head] = Nothing",
    ];
    for form in forms {
        assert!(
            is_vb_value_bound(
                "Head",
                &reference("move", "Head.SWP_NOSIZE", "Caller.vb", 4),
                &with_line(form)
            ),
            "{form}"
        );
    }
}

// Fork vbnet-receivers.ts:406 reads a declaration's names, not the names its initializer or type mentions.
#[test]
fn zut_names_used_but_not_declared_do_not_bind() {
    for form in [
        "        Dim g = Head.Size",
        "        Dim x As Head",
        "        For Each x In Head.Items",
        "        Dim y = Other.Head",
    ] {
        assert!(
            !is_vb_value_bound(
                "Head",
                &reference("move", "Head.SWP_NOSIZE", "Caller.vb", 4),
                &with_line(form)
            ),
            "{form}"
        );
    }
}
