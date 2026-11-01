//! `js_number`: a JSON argument read as JavaScript's `Number()` reads it.

use serde_json::Value;

/// JavaScript's `Number(value)` for a JSON value: a number as it is, a boolean as 0 or 1, a string trimmed (empty
/// is 0, anything not a number is NaN), and anything else NaN. (`Number([5])` is 5 in JavaScript; an array is NaN
/// here, an argument no client sends.)
pub fn js_number(value: &Value) -> f64 {
    match value {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::String(s) => {
            let s = s.trim();
            if s.is_empty() {
                0.0
            } else {
                s.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}
