//! `ToolRegistry`'s default: the empty registry.

use super::ToolRegistry;

impl Default for ToolRegistry {
    fn default() -> ToolRegistry {
        ToolRegistry::new()
    }
}
