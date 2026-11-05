use serde_json::json;
use super::FenceKind;

// Fork fences.ts:45-50.
#[test]
fn fence_kind_parse_default_and_known_values() {
    assert_eq!(FenceKind::parse(None), Ok(FenceKind::Index));
    assert_eq!(FenceKind::parse(Some(&json!("index"))), Ok(FenceKind::Index));
    assert_eq!(FenceKind::parse(Some(&json!("release"))), Ok(FenceKind::Release));
    assert_eq!(serde_json::to_value(FenceKind::Index).unwrap(), json!("index"));
    assert_eq!(serde_json::from_value::<FenceKind>(json!("release")).unwrap(), FenceKind::Release);
}

// Fork fences.ts:45-50: String(raw), not JSON rendering, is used in the error.
#[test]
fn fence_kind_parse_unknown_uses_javascript_string_conversion() {
    for (value, text) in [
        (json!("bad"), "bad"), (json!(null), "null"), (json!(true), "true"),
        (json!(42), "42"), (json!({"a": 1}), "[object Object]"),
        (json!([1, null, false, {"x": 1}, [2, 3]]), "1,,false,[object Object],2,3"),
    ] {
        assert_eq!(FenceKind::parse(Some(&value)), Err(format!("unknown fence kind: {text}")));
    }
}
