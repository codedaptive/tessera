//! `ToolResult::text`: the usual answer, one text item.

use super::{ToolContent, ToolResult};

impl ToolResult {
    /// An answer of one text item, not an error.
    pub fn text(text: impl Into<String>) -> ToolResult {
        ToolResult {
            content: vec![ToolContent {
                kind: "text".to_string(),
                text: text.into(),
            }],
            is_error: false,
        }
    }
}
