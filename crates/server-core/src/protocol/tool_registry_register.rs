//! `ToolRegistry::register`.

use super::{Tool, ToolRegistry};

impl ToolRegistry {
    /// Adds `tool` at the end; a tool whose name is already registered replaces that one in its place, so a
    /// name always means one tool and the listing order stays stable.
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        match self.tools.iter().position(|t| t.name() == tool.name()) {
            Some(i) => self.tools[i] = tool,
            None => self.tools.push(tool),
        }
    }
}
