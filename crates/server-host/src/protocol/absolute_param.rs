//! `absolute_param`: an absolute path a CLI control request carries.

use ::server_core::protocol::ErrorCode;
use serde_json::Value;
use std::path::Path;

/// The absolute path in `params[key]`, or the invalid-params error naming `key`: missing, not a string or blank
/// ("Missing <key>"), or not absolute ("The <key> must be an absolute path: <value>").
pub(super) fn absolute_param<'a>(params: Option<&'a Value>, key: &str) -> Result<&'a Path, (ErrorCode, String)> {
    let value = match params.and_then(|p| p.get(key)).and_then(Value::as_str) {
        Some(value) if !value.trim().is_empty() => value,
        _ => return Err((ErrorCode::InvalidParams, format!("Missing {key}"))),
    };
    if !Path::new(value).is_absolute() {
        return Err((ErrorCode::InvalidParams, format!("The {key} must be an absolute path: {value}")));
    }
    Ok(Path::new(value))
}
