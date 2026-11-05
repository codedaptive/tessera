use super::rg_bytes::rg_bytes;
use serde_json::json;

#[test]
fn text_takes_precedence_and_base64_decodes() {
    assert_eq!(
        rg_bytes(&json!({"text":"é", "bytes":"YQ=="})),
        Some("é".as_bytes().to_vec())
    );
    assert_eq!(rg_bytes(&json!({"bytes":"Y!Q=="})), Some(b"a".to_vec()));
    assert_eq!(rg_bytes(&json!({})), None);
}
