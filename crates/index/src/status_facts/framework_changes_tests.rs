use super::{framework_changes, FrameworkChanges};

#[test]
fn since_only_added() {
    // fork index.ts:1097-1117
    assert_eq!(framework_changes(Some(r#"{"added":["react"]}"#), None, || panic!("not detected")),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec![] }));
}

#[test]
fn since_only_removed() {
    // fork index.ts:1097-1117
    assert_eq!(framework_changes(Some(r#"{"removed":["vue"]}"#), None, || panic!("not detected")),
        Some(FrameworkChanges { added: vec![], removed: vec!["vue".into()] }));
}

#[test]
fn since_empty() {
    // fork index.ts:1101-1108
    assert_eq!(framework_changes(Some(""), None, || panic!("not detected")), None);
}

#[test]
fn since_garbage() {
    // fork index.ts:1101-1108
    assert_eq!(framework_changes(Some("not json"), None, || panic!("not detected")), None);
}

#[test]
fn since_non_array_fields() {
    // fork index.ts:1098-1106
    assert_eq!(framework_changes(Some(r#"{"added":"react","removed":42}"#), None, || panic!("not detected")), None);
}

#[test]
fn since_skips_non_string_entries() {
    // fork index.ts:1098-1106
    assert_eq!(framework_changes(Some(r#"{"added":[false,"react",null],"removed":[7,"vue"]}"#), None, || panic!("not detected")),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec!["vue".into()] }));
}

#[test]
fn absent_at_index_does_not_detect() {
    // fork index.ts:168-176, 1109-1115
    assert_eq!(framework_changes(None, None, || panic!("detection called")), None);
}

#[test]
fn empty_at_index_does_not_detect() {
    // fork index.ts:168-176, 1109-1115
    assert_eq!(framework_changes(None, Some(""), || panic!("detection called")), None);
}

#[test]
fn non_string_at_index_does_not_detect() {
    // fork index.ts:168-176, 1109-1115
    assert_eq!(framework_changes(None, Some(r#"["vue",2]"#), || panic!("detection called")), None);
}

#[test]
fn detects_added_and_removed() {
    // fork index.ts:1109-1117
    assert_eq!(framework_changes(None, Some(r#"["vue","shared"]"#), || vec!["react".into(), "shared".into()]),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec!["vue".into()] }));
}

#[test]
fn union_deduplicates_and_sorts() {
    // fork index.ts:1097-1117
    assert_eq!(framework_changes(Some(r#"{"added":["z","a","z"],"removed":["y","b","y"]}"#),
        Some(r#"["y","c"]"#), || vec!["z".into(), "d".into()]),
        Some(FrameworkChanges { added: vec!["a".into(), "d".into(), "z".into()], removed: vec!["b".into(), "c".into(), "y".into()] }));
}

#[test]
fn unchanged_frameworks_return_none() {
    // fork index.ts:1109-1117
    assert_eq!(framework_changes(None, Some(r#"["vue","react"]"#), || vec!["react".into(), "vue".into()]), None);
}
