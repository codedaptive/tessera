//! `module_json`: a module as the json report prints it.

use super::impacted_json::impacted_json;
use crate::blast::Module;
use serde_json::{json, Value};

/// `m` in the fork's object order (blast.ts:532): `label`, `labelSource` (always `"symbol"`: CodeGraph has no
/// concept nodes, so every label comes from a symbol's name), `key`, `files`, `symbols`, `from`.
pub(crate) fn module_json(m: &Module) -> Value {
    json!({
        "label": m.label,
        "labelSource": "symbol",
        "key": m.key,
        "files": m.files,
        "symbols": m.symbols.iter().map(impacted_json).collect::<Vec<_>>(),
        "from": m.from,
    })
}
