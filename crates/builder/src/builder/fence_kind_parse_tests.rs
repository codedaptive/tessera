use crate::FenceKind;
use serde_json::json;

// Fork fences.ts:45-50.
#[test]
fn fence_kind_parse_accepts_default_and_known_kinds() {
    assert_eq!(FenceKind::parse(None), Ok(FenceKind::Index));
    assert_eq!(FenceKind::parse(Some(&json!("index"))), Ok(FenceKind::Index));
    assert_eq!(FenceKind::parse(Some(&json!("release"))), Ok(FenceKind::Release));
}

// Fork fences.ts:49: the refusal names the value as `String(raw)` does, so a string shows bare.
#[test]
fn fence_kind_parse_rejects_every_other_scalar_with_its_text() {
    for (value, error) in [
        (json!(null), "unknown fence kind: null"),
        (json!("x"), "unknown fence kind: x"),
        (json!(false), "unknown fence kind: false"),
        (json!(12), "unknown fence kind: 12"),
    ] {
        assert_eq!(FenceKind::parse(Some(&value)), Err(error.to_string()));
    }
}

// Fork fences.ts:46-49: only the two kinds are accepted, case included; arrays and objects are refused with their
// compact JSON.
#[test]
fn fence_kind_parse_refuses_arrays_and_objects() {
    for (value, error) in [
        (json!([1, 2]), "unknown fence kind: [1,2]"),
        (json!({"x": 1}), "unknown fence kind: {\"x\":1}"),
        (json!("Index"), "unknown fence kind: Index"),
    ] {
        assert_eq!(FenceKind::parse(Some(&value)), Err(error.to_string()));
    }
}
