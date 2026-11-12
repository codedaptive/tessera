use crate::parse_staged_entries::parse_staged_entries;

#[test]
fn unit_a_preserves_paths_and_marks_gitlinks() {
    let input = "100644 abc 0\tsrc/a b.rs\0160000 def 0\tmodules/lib\0100755 fed 0\tcafé\0";
    assert_eq!(
        parse_staged_entries(input),
        vec![("src/a b.rs".to_string(), false), ("modules/lib".to_string(), true), ("café".to_string(), false)]
    );
}

#[test]
fn unit_a_skips_entries_without_tabs() {
    assert_eq!(
        parse_staged_entries("invalid\0100644 abc 0\tvalid\0also invalid\0"),
        vec![("valid".to_string(), false)]
    );
}
