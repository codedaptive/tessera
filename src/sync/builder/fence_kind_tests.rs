use super::FenceKind;

// Fork fences.ts:39-43.
#[test]
fn fence_kinds_have_the_wire_spellings() {
    for (kind, name) in [(FenceKind::Index, "index"), (FenceKind::Release, "release")] {
        assert_eq!(serde_json::to_value(kind).unwrap(), name);
        assert_eq!(serde_json::from_value::<FenceKind>(serde_json::json!(name)).unwrap(), kind);
    }
}
