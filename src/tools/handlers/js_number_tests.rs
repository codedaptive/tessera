use serde_json::json;

use super::js_number::js_number;

#[test]
fn numbers_booleans_and_strings_read_as_javascript_reads_them() {
    assert_eq!(js_number(&json!(3.5)), 3.5);
    assert_eq!(js_number(&json!(true)), 1.0);
    assert_eq!(js_number(&json!(false)), 0.0);
    assert_eq!(js_number(&json!(" 12 ")), 12.0);
    assert_eq!(js_number(&json!("")), 0.0);
    assert!(js_number(&json!("twelve")).is_nan());
    assert!(js_number(&json!(null)).is_nan());
    assert!(js_number(&json!({"a": 1})).is_nan());
}
