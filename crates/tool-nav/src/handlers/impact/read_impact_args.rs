//! `read_impact_args`: the `format` argument of a `codegraph_impact` call.

use serde_json::{Map, Value};

/// Whether the call asks for JSON: `format` absent, JSON null or `"text"` is text (`false`), `"json"` is JSON
/// (`true`). Refused with orphans' guidance for the same argument: any other string as
/// `✗ format must be text or json, got "<format>"`, any other value as `✗ format must be text or json.`.
pub(crate) fn read_impact_args(args: &Map<String, Value>) -> Result<bool, String> {
    match args.get("format") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::String(format)) if format == "text" => Ok(false),
        Some(Value::String(format)) if format == "json" => Ok(true),
        Some(Value::String(format)) => Err(format!("✗ format must be text or json, got \"{format}\"")),
        Some(_) => Err("✗ format must be text or json.".into()),
    }
}
