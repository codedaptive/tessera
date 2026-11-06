//! The `serverInfo` of the `initialize` answer.

use serde_json::{json, Value};

/// `{"name": "codegraph", "version": <this crate's version>}`. The name is the fork's, so clients and the
/// worktree hook (`mcp__codegraph__*`) see the same server whichever implementation answers.
pub fn server_info() -> Value {
    json!({"name": "codegraph", "version": env!("CARGO_PKG_VERSION")})
}
