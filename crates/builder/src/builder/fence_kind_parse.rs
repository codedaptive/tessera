//! `FenceKind::parse`: the kind a `fence` request carries (4fdda779 fences.ts:45-50).

use serde_json::Value;

use super::FenceKind;

impl FenceKind {
    /// The kind is IPC data: absent is `Index`, `"index"` and `"release"` (case as written) are theirs, and anything
    /// else, a present `null` included, is refused as "unknown fence kind: <value>". The value reads as the fork's
    /// `String(raw)` does for a string (bare), `null`, a number or a boolean; an array or an object reads as its
    /// compact JSON (`[1,2]`, `{"x":1}`).
    pub fn parse(raw: Option<&Value>) -> Result<FenceKind, String> {
        match raw {
            None => Ok(FenceKind::Index),
            Some(Value::String(kind)) if kind == "index" => Ok(FenceKind::Index),
            Some(Value::String(kind)) if kind == "release" => Ok(FenceKind::Release),
            Some(Value::String(kind)) => Err(format!("unknown fence kind: {kind}")),
            Some(other) => Err(format!("unknown fence kind: {other}")),
        }
    }
}
