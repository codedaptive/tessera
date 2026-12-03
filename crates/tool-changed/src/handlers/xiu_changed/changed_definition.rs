//! `changed_definition`: the MCP definition of `codegraph_changed` (Xiu's A4).

use serde_json::{json, Value};

/// The definition of Xiu's A4 (server spec rule 38): the repo-relative paths of files that changed.
pub fn changed_definition() -> Value {
    json!({
        "name": "codegraph_changed",
        "description": concat!(
            "Re-reads the accepted files into the index now, so the next answer about each reflects the file on disk. ",
            "Answers which paths it accepted, which it refused and why in plain words, and how many files changed. ",
            "A path outside the project, or one Tessera does not index, is refused."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {
                    "type": "string",
                    "description": "REQUIRED: the root path of the code to query (or any directory inside it); the index of the repository it is in is the one used. There is no default project."
                },
                "paths": {
                    "type": "array",
                    "items": {"type": "string"},
                    "description": "Repo-relative paths of the files that changed"
                }
            },
            "required": ["paths"]
        },
        // Not the read-only annotations every query tool carries: this tool writes the index.
        "annotations": {
            "readOnlyHint": false,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        }
    })
}
