use super::is_vb_module_member;
use super::match_vb_type_member_read_tests::{fixture, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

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
    assert!(is_vb_module_member("Win32", &ctx));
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
    assert!(!is_vb_module_member("Win32", &ctx));
}

/// A `Module Globals` in `G.vb` whose one field is spelled `member`.
fn with_module_field(member: &str) -> MemoryContext {
    let mut ctx = fixture();
    ctx.add_file(
        "G.vb",
        &format!("Public Module Globals\n    Public {member} As Object\nEnd Module\n"),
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
        member,
        &format!("Globals::{member}"),
        "G.vb",
        2,
        2,
    ));
    ctx
}

// Fork vbnet-receivers.ts:511-517 finds a module's member by its lowercased name, so its case does not matter.
#[test]
fn zut_module_field_binds_the_receiver_case_aside() {
    for member in ["win32", "Win32", "WIN32", "wIN32"] {
        assert!(
            is_vb_module_member("Win32", &with_module_field(member)),
            "{member}"
        );
    }
}
