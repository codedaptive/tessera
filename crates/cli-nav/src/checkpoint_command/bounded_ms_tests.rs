use super::bounded_ms::bounded_ms;

#[test]
fn unset_and_invalid_values_are_the_default() {
    for raw in [None, Some(""), Some("   "), Some("-1"), Some("1.5"), Some("abc"), Some("+5"), Some("1 2")] {
        assert_eq!(bounded_ms(raw, 7, 100), 7, "{raw:?}");
    }
}

#[test]
fn trimmed_digits_are_taken_up_to_the_ceiling() {
    for (raw, expected) in [(" 42 ", 42), ("0", 0), ("100", 100), ("101", 100), ("007", 7)] {
        assert_eq!(bounded_ms(Some(raw), 7, 100), expected, "{raw:?}");
    }
}

#[test]
fn digits_too_large_for_u64_are_the_ceiling() {
    assert_eq!(bounded_ms(Some("18446744073709551616"), 7, 100), 100);
}
