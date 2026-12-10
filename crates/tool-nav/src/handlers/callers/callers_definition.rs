//! `callers_definition`: the MCP definition of `callers`.

use serde_json::{json, Value};

use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;

/// The fork's entry in its `tools` list: name, description, the input schema (`symbol`, `file`, `limit`, `format`,
/// `projectPath`, `symbol` required) and the read-only annotations. `format` (`text` or `json`, as impact takes it) is
/// Tessera's own, for the JSON answer carrying the completeness object and `indexState` (SPEC-codegraph-server rules
/// 45 and 53), and so is the description's closing tokens-saved sentence (rule 29); the rest is the fork's, word for
/// word.
pub fn callers_definition() -> Value {
    json!({
        "name": "callers",
        "description": "List functions that call <symbol>. For the full flow, use explore. When the tokens-saved line is on, the answer opens with `[ccting] saved ≈ N tokens (estimate)`: an estimate of the reading this answer replaced (the files holding its symbols, at characters / 4, less the answer). It is off by default; `savings_line = true` in ~/.config/ccting/config.toml, CCTING_TOKENS_SAVED=1 or a session key turns it on. Every estimate is logged to ~/.local/state/ccting/savings.jsonl.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "symbol": {
                    "type": "string",
                    "description": "Name of the function, method, or class to find callers for",
                },
                "file": {
                    "type": "string",
                    "description": "Narrow to the definition in this file (path or suffix) when several same-named symbols exist (e.g. one UserService per app in a monorepo)",
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum number of callers to return (default: 20)",
                    "default": 20,
                },
                "format": {
                    "type": "string",
                    "description": "Output format. Default text.",
                    "enum": ["text", "json"],
                },
                "projectPath": project_path_property(),
            },
            "required": ["symbol"],
        },
        "annotations": read_only_annotations(),
    })
}
