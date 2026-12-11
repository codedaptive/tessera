//! `unsupported_json`: the object C1 and C2 answer for a language other than Rust or Python (server spec rule 57).

use serde_json::{json, Value};

/// `{"unsupported": "not supported for <language> yet"}` for `language`, with no other key: the caller adds the
/// index state it is answered in.
pub(crate) fn unsupported_json(language: &str) -> Value {
    json!({ "unsupported": format!("not supported for {language} yet") })
}
