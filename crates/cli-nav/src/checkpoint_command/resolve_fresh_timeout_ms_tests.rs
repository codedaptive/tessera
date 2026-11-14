use super::resolve_fresh_timeout_ms::resolve_fresh_timeout_ms;

#[test]
fn defaults_invalid_values_and_clamps_digits() {
    for (raw, expected) in [(None, 30000), (Some(""), 30000), (Some("-1"), 30000), (Some("1.5"), 30000), (Some("abc"), 30000), (Some(" 500 "), 500), (Some("999999"), 600000), (Some("0"), 0), (Some("600000"), 600000), (Some("999999999999999999999999999999"), 600000)] {
        assert_eq!(resolve_fresh_timeout_ms(raw), expected, "{raw:?}");
    }
}
