use super::parse_name_status::parse_name_status;
use super::{ChangeStatus, ChangedFile};

fn file(path: &str, status: ChangeStatus, old_path: Option<&str>) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        status,
        old_path: old_path.map(str::to_owned),
        ranges: vec![],
        hunks: vec![],
        ranges_unread: false,
    }
}

#[test]
fn parses_statuses_renames_and_copies() {
    let files = parse_name_status(
        "R096\0src/old.ts\0src/new.ts\0C075\0a\0b\0D\0gone\0M\0kept\0A\0fresh\0T\0type\0",
    );
    assert_eq!(
        files,
        vec![
            file("src/new.ts", ChangeStatus::Renamed, Some("src/old.ts")),
            file("b", ChangeStatus::Renamed, Some("a")),
            file("gone", ChangeStatus::Deleted, None),
            file("kept", ChangeStatus::Modified, None),
            file("fresh", ChangeStatus::Added, None),
            file("type", ChangeStatus::Modified, None),
        ]
    );
}

#[test]
fn empty_fields_are_skipped() {
    assert_eq!(
        parse_name_status("\0M\0\0x\0\0A\0y\0"),
        vec![
            file("x", ChangeStatus::Modified, None),
            file("y", ChangeStatus::Added, None),
        ]
    );
    assert_eq!(parse_name_status(""), vec![]);
}

#[test]
fn truncated_records_stop_without_emitting_partial_files() {
    assert_eq!(
        parse_name_status("M\0x\0R100\0old\0"),
        vec![file("x", ChangeStatus::Modified, None)]
    );
    assert_eq!(parse_name_status("A\0"), vec![]);
}
