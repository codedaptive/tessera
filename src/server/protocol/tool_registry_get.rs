//! `ToolRegistry::get`.

use super::{Tool, ToolRegistry};

impl ToolRegistry {
    /// The tool registered under exactly `name`, if any.
    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools
            .iter()
            .find(|t| t.name() == name)
            .map(|t| t.as_ref())
    }
}
