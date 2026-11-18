use super::parse_vb_type_member_read;

// Fork vbnet-receivers.ts:1445, :1482, :1505, :1509.
#[test]
fn zut_parses_and_unescapes_one_member_path() {
    assert_eq!(
        parse_vb_type_member_read("[Win32].[SWP_NOSIZE]"),
        Some(("Win32".into(), "SWP_NOSIZE".into()))
    );
    assert_eq!(
        parse_vb_type_member_read("_Type.Member2"),
        Some(("_Type".into(), "Member2".into()))
    );
}

// Fork vbnet-receivers.ts:1445, :1505, :1509.
#[test]
fn zut_rejects_non_member_paths_and_special_receivers() {
    for name in [
        "{Node}.Value",
        "a.b.c",
        "Me.X",
        "myclass.X",
        "MYBASE.X",
        "x",
        "x.",
        ".x",
        "1a.b",
        "a.[b",
        "a.b-c",
    ] {
        assert_eq!(parse_vb_type_member_read(name), None, "{name}");
    }
}
