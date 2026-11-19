use super::object_field::ObjectField;

// Fork object-literal.ts:77-79,119.
#[test]
fn zut_field_equality_distinguishes_text_and_key_offset() {
    let field = ObjectField { text: " '/x'", at: 3 };
    assert_eq!(field, field.clone());
    assert_ne!(field, ObjectField { text: " '/y'", at: 3 });
    assert_ne!(field, ObjectField { text: " '/x'", at: 4 });
}
