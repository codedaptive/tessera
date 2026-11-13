//! `js_number`: a JSON argument read as JavaScript's `Number()` reads it.

use serde_json::Value;

/// JavaScript's `Number(value)` for a JSON value: a number as it is, a boolean as 0 or 1, a string trimmed and read
/// as JavaScript reads it, and anything else NaN. (`Number([5])` is 5 in JavaScript; an array is NaN here, an
/// argument no client sends.)
pub fn js_number(value: &Value) -> f64 {
    match value {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::String(s) => string_number(s.trim()),
        _ => f64::NAN,
    }
}

/// A trimmed string as `Number()` reads it: empty is 0; `0x`, `0o` and `0b` (either case) prefix an unsigned
/// integer in base 16, 8 or 2; `Infinity` with an optional sign, in exactly that case, is infinite; otherwise a
/// decimal literal, and anything else NaN.
fn string_number(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    if let Some(radix) = radix_of(s) {
        return radix_integer(&s[2..], radix);
    }
    let unsigned = s.strip_prefix(['+', '-']).unwrap_or(s);
    match unsigned.chars().next() {
        // Rust's parser also takes `inf`, `infinity` and `nan` in any case, which JavaScript reads as NaN.
        Some(c) if c.is_ascii_digit() || c == '.' => s.parse::<f64>().unwrap_or(f64::NAN),
        _ if unsigned == "Infinity" && s.starts_with('-') => f64::NEG_INFINITY,
        _ if unsigned == "Infinity" => f64::INFINITY,
        _ => f64::NAN,
    }
}

/// The base a `0x`, `0o` or `0b` prefix names, in either case.
fn radix_of(s: &str) -> Option<u32> {
    match s.get(..2)? {
        "0x" | "0X" => Some(16),
        "0o" | "0O" => Some(8),
        "0b" | "0B" => Some(2),
        _ => None,
    }
}

/// The digits in `radix`, accumulated in f64 so a value past 2^53 rounds as JavaScript's does; no digits, or one
/// outside the base, is NaN.
fn radix_integer(digits: &str, radix: u32) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    digits
        .chars()
        .try_fold(0.0, |acc, c| c.to_digit(radix).map(|d| acc * f64::from(radix) + f64::from(d)))
        .unwrap_or(f64::NAN)
}
