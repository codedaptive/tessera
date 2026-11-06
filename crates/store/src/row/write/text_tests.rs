//! `text`.

use super::text;
use crate::store::row::SqlValue;

#[test]
fn text_is_kept_as_is() {
    assert_eq!(text("x"), SqlValue::Text("x".into()));
    assert_eq!(text(""), SqlValue::Text(String::new()));
}
