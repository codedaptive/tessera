use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_reading_source_preserves_cr_and_rejects_missing_or_outside_paths() {
    let fixture = TestProject::with_rows("source-read", &[], &[], &[], false);
    let project = fixture.open();
    std::fs::write(fixture.root().join("a.ts"), "  a\r\n\tb\r\n").unwrap();
    let snapshot = read_explore_file(&project, "a.ts").unwrap();
    assert_eq!(snapshot.text, "  a\r\n\tb\r\n");
    assert!(!snapshot.fingerprint.is_empty());
    assert!(!snapshot.stale);
    assert!(read_explore_file(&project, "missing.ts").is_err());
    assert!(read_explore_file(&project, "../a.ts").is_err());
}
