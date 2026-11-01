//! `read_files_args`: read `codegraph_files`'s arguments as the fork does.

use serde_json::{Map, Value};

use super::files_args::FilesArgs;
use super::files_format::FilesFormat;

/// The arguments of one call, read with the fork's JavaScript coercions: a `path` or `pattern` that is not a
/// non-empty string counts as absent (the server refused any non-string one already, as the fork's `execute` does);
/// `format` is `flat` or `grouped` when it says so and `tree` otherwise; `includeMetadata` is off only for `false`;
/// `maxDepth`, unless absent or null, is read as JavaScript's `Number()` reads it and clamped to 1..=20.
pub fn read_files_args(args: &Map<String, Value>) -> FilesArgs {
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let format = match args.get("format").and_then(Value::as_str) {
        Some("flat") => FilesFormat::Flat,
        Some("grouped") => FilesFormat::Grouped,
        _ => FilesFormat::Tree,
    };
    let max_depth = match args.get("maxDepth") {
        None | Some(Value::Null) => None,
        Some(value) => Some(js_number(value).clamp(1.0, 20.0)),
    };
    FilesArgs {
        path: text("path"),
        pattern: text("pattern"),
        format,
        include_metadata: args.get("includeMetadata") != Some(&Value::Bool(false)),
        max_depth,
    }
}

/// JavaScript's `Number(value)` for a JSON value: a number as it is, a boolean as 0 or 1, a string trimmed (empty
/// is 0, anything not a number is NaN), and anything else NaN. (`Number([5])` is 5 in JavaScript; an array is NaN
/// here, an argument no client sends.) `f64::clamp` keeps NaN, as `Math.max(1, Math.min(20, NaN))` does.
fn js_number(value: &Value) -> f64 {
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
