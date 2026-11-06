//! `ToolRegistry::new`.

use super::ToolRegistry;

impl ToolRegistry {
    /// A registry with no tools.
    pub fn new() -> ToolRegistry {
        ToolRegistry { tools: Vec::new() }
    }
}
