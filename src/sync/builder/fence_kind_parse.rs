//! Parse a fence kind from IPC data (4fdda779 fences.ts:45-50).

use serde_json::Value;

use super::FenceKind;

impl FenceKind {
    /// Absent means index; unknown values use JavaScript's String conversion in the refusal.
    pub fn parse(raw: Option<&Value>) -> Result<FenceKind, String> {
        match raw {
            None => Ok(FenceKind::Index),
            Some(Value::String(kind)) if kind == "index" => Ok(FenceKind::Index),
            Some(Value::String(kind)) if kind == "release" => Ok(FenceKind::Release),
            Some(value) => Err(format!("unknown fence kind: {}", js_string(value))),
        }
    }
}

fn js_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Object(_) => "[object Object]".into(),
        Value::Array(items) => items.iter().map(|item| {
            if item.is_null() { String::new() } else { js_string(item) }
        }).collect::<Vec<_>>().join(","),
        _ => value.to_string(),
    }
}
