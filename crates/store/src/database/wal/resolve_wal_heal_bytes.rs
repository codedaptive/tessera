//! Resolve the WAL heal threshold with the fork's JavaScript `Number()` conversion.

const DEFAULT_BYTES: u64 = 64 * 1024 * 1024;

/// Parse an override in MiB; invalid, non-finite or non-positive values use 64 MiB.
/// Positive fractions are floored to bytes, saturating at the largest `u64`.
pub fn resolve_wal_heal_bytes(env_value: Option<&str>) -> u64 {
    let Some(number) = env_value.and_then(|value| number(value.trim_matches(js_whitespace))) else {
        return DEFAULT_BYTES;
    };
    if !number.is_finite() || number <= 0.0 {
        return DEFAULT_BYTES;
    }
    // Rust's float-to-integer conversion saturates, including when the multiplication overflows.
    (number * 1_048_576.0).floor() as u64
}

fn number(value: &str) -> Option<f64> {
    let radix = match value.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => return value.parse().ok(),
    };
    let digits = &value[2..];
    if digits.is_empty() {
        return None;
    }
    digits.chars().try_fold(0.0, |number, digit| {
        digit
            .to_digit(radix)
            .map(|digit| number * f64::from(radix) + f64::from(digit))
    })
}

fn js_whitespace(character: char) -> bool {
    // ECMAScript trims BOM and excludes Unicode NEXT LINE, unlike Rust's default trim.
    matches!(character, '\u{0009}'..='\u{000d}' | ' ' | '\u{00a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}'
        | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
