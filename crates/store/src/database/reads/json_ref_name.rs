//! `json_ref_name`: SQLite's guarded `json_extract(metadata, '$.refName')` with its result storage class.

use serde::de::IgnoredAny;

use crate::store::row::SqlValue;

/// Extract the first top-level `refName` with SQLite's storage class: decode strings, compact arrays/objects
/// without rewriting keys, number spellings or string escapes, and retain numeric/boolean scalars for SQL's
/// dotted-prefix coercion. The Kit has no JSON expression, so this mirrors that extraction in Rust.
pub(in crate::store::database) fn json_ref_name(metadata: &str) -> Option<SqlValue> {
    // IgnoredAny validates the entire document without converting large numbers or collapsing duplicate keys.
    serde_json::from_str::<IgnoredAny>(metadata).ok()?;
    let mut remaining = metadata.trim_start().strip_prefix('{')?.trim_start();
    while !remaining.starts_with('}') {
        let mut keys = serde_json::Deserializer::from_str(remaining).into_iter::<String>();
        let key = keys.next()?.ok()?;
        remaining = remaining[keys.byte_offset()..]
            .trim_start()
            .strip_prefix(':')?
            .trim_start();
        let mut values = serde_json::Deserializer::from_str(remaining).into_iter::<IgnoredAny>();
        values.next()?.ok()?;
        let end = values.byte_offset();
        let raw = &remaining[..end];
        if key == "refName" {
            return match raw.as_bytes().first()? {
                b'"' => serde_json::from_str(raw).ok().map(SqlValue::Text),
                b'[' | b'{' => Some(SqlValue::Text(compact(raw))),
                b't' => Some(SqlValue::Integer(1)),
                b'f' => Some(SqlValue::Integer(0)),
                b'n' => None,
                _ => raw
                    .parse::<i64>()
                    .map(SqlValue::Integer)
                    .ok()
                    .or_else(|| raw.parse::<f64>().ok().map(SqlValue::Real)),
            };
        }
        remaining = remaining[end..].trim_start();
        if let Some(rest) = remaining.strip_prefix(',') {
            remaining = rest.trim_start();
        }
    }
    None
}

/// SQLite's JSON text compaction removes only JSON whitespace outside strings, preserving lexical contents.
fn compact(raw: &str) -> String {
    let mut result = String::with_capacity(raw.len());
    let (mut quoted, mut escaped) = (false, false);
    for c in raw.chars() {
        if quoted {
            result.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                quoted = false;
            }
        } else if c == '"' {
            quoted = true;
            result.push(c);
        } else if !matches!(c, ' ' | '\t' | '\n' | '\r') {
            result.push(c);
        }
    }
    result
}
