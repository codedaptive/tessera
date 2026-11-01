//! `search_definition`: the MCP definition of `codegraph_search`.

use serde_json::{json, Value};

use crate::tools::handlers::project_path_property::project_path_property;
use crate::tools::handlers::read_only_annotations::read_only_annotations;

/// The fork's entry in its `tools` list: name, description, the input schema (`query`, `kind`, `limit`,
/// `scope`, `projectPath`, in that order, `query` required) and the read-only annotations. `scope: "repo"`
/// lifts the session focus for one call; fresh/checkpoint flags belong to the freshness feature.
pub fn search_definition() -> Value {
    json!({
        "name": "codegraph_search",
        "description": "Quick symbol search by name. Returns locations only (no code). Use codegraph_explore instead to get the actual source / understand an area in one call.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Symbol name or partial name (e.g., \"auth\", \"signIn\", \"UserService\")",
                },
                "kind": {
                    "type": "string",
                    "description": "Filter by node kind",
                    "enum": ["function", "method", "class", "interface", "type", "variable", "route", "component"],
                },
                "limit": {
                    "type": "number",
                    "description": "Maximum results (default: 10)",
                    "default": 10,
                },
                "scope": {
                    "type": "string",
                    "description": "Results stay inside the directories this session was started with (--focus). Pass \"repo\" to search the whole repository for this call. Has no effect when the session has no focus.",
                    "enum": ["focus", "repo"],
                },
                "projectPath": project_path_property(),
            },
            "required": ["query"],
        },
        "annotations": read_only_annotations(),
    })
}
