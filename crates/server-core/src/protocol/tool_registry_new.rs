//! `ToolRegistry::new`.

use super::ToolRegistry;

impl ToolRegistry {
    /// A registry with no tools, no CLI commands and no CLI index gate.
    pub fn new() -> ToolRegistry {
        ToolRegistry { tools: Vec::new(), cli_commands: Vec::new(), cli_index_gate: None }
    }
}
