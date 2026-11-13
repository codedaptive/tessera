//! `js_number_value`: an `f64` as a JSON value that prints the way JavaScript prints the number.

use serde_json::Value;

/// JavaScript's largest exactly representable integer plus one (`Number.MAX_SAFE_INTEGER + 1`): below it an
/// integral `f64` converts to `i64` without loss.
const SAFE_INTEGER_LIMIT: f64 = 9_007_199_254_740_992.0;

/// `x` as JavaScript's `JSON.stringify` and template strings print it: an integral value without a fraction (`1`,
/// not serde's `1.0`), any other finite value in its shortest round-trip form (`0.4`), and a non-finite one as
/// `null`, as `JSON.stringify` does.
pub(super) fn js_number_value(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < SAFE_INTEGER_LIMIT {
        // Exact: the value is integral and inside i64's range. `-0.0` becomes `0`, as JavaScript prints it.
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}
