use super::match_column::match_column;
use serde_json::json;

#[test]
fn converts_rg_byte_offsets_to_utf16_for_text_and_base64() {
    assert_eq!(
        match_column(&json!({"text": "é😀x"}), &json!([{"start": 6}])),
        Some(3)
    );
    assert_eq!(
        match_column(&json!({"bytes": "w6nwn5iAeA=="}), &json!([{"start": 6}])),
        Some(3)
    );
}

#[test]
fn no_first_submatch_has_no_column() {
    assert_eq!(match_column(&json!({"text": "abc"}), &json!([])), None);
}
