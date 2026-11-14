use super::resolve_fresh_settle_timeout_ms::resolve_fresh_settle_timeout_ms;

#[test]
fn defaults_invalid_values_and_clamps_digits() {
    for (raw, expected) in [(None, 600000), (Some(""), 600000), (Some("-1"), 600000), (Some("1.5"), 600000), (Some("abc"), 600000), (Some(" 500 "), 500), (Some("9999999"), 3600000), (Some("0"), 0), (Some("3600000"), 3600000), (Some("999999999999999999999999999999"), 3600000)] {
        assert_eq!(resolve_fresh_settle_timeout_ms(raw), expected, "{raw:?}");
    }
}
