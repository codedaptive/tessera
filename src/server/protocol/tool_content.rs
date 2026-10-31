//! One content item of a tool answer.

use serde::{Deserialize, Serialize};

/// One item of a tool answer's `content` array, `{"type": "text", "text": ...}` on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolContent {
    /// The MCP content type; the server's tools answer `text`.
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}
